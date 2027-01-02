//! Explicit shared theme persistence and live reload. A dedicated bounded worker
//! serializes write intents and watches settings; rendering never reads files.
use super::theme::set_font_scale;
use crate::{DesktopTheme, FontScale, active_theme, set_theme};
use bd_theme::{
    Theme,
    settings::{Appearance, ThemeStore},
};
use gpui::{App, AppContext, Global};
use std::{
    sync::{Arc, Mutex, mpsc},
    time::Duration,
};

/// Why a shared appearance setting was not read or saved.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ThemeError {
    /// This process is not watching shared settings, so nothing can be saved.
    NotSyncing,
    /// Earlier selections are still being written.
    Busy,
    /// The settings could not be read or are invalid.
    Unavailable,
    /// The selection could not be written.
    NotSaved,
    /// The selection was written but could not be read back.
    Unconfirmed,
}

impl std::fmt::Display for ThemeError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(match self {
            Self::NotSyncing => "Shared appearance settings are not in use",
            Self::Busy => "Appearance selection busy; try again",
            Self::Unavailable => "Shared appearance settings invalid or unavailable",
            Self::NotSaved => "Appearance not saved; settings busy or invalid",
            Self::Unconfirmed => "Shared appearance settings changed or unavailable after save",
        })
    }
}
impl std::error::Error for ThemeError {}

#[derive(Clone, Debug, PartialEq, Eq)]
struct State {
    theme: DesktopTheme,
    font_scale: FontScale,
    error: Option<ThemeError>,
}
#[derive(Clone, Copy)]
enum Intent {
    Theme(DesktopTheme),
    FontScale(FontScale),
}
struct Broker {
    send: mpsc::SyncSender<Intent>,
    state: Arc<Mutex<State>>,
}
impl Global for Broker {}
fn desktop(theme: Theme) -> DesktopTheme {
    DesktopTheme::from_id(theme.name()).unwrap_or_default()
}
// Missing/deleted settings do not reset either active field. A new valid
// explicit value may update one field without disturbing the other.
fn follow(state: &mut State, observed: Appearance, current: Appearance) {
    if current.theme != observed.theme
        && let Some(theme) = current.theme
    {
        state.theme = desktop(theme);
    }
    if current.font_scale != observed.font_scale
        && let Some(scale) = current.font_scale
    {
        state.font_scale = scale;
    }
}
impl Broker {
    fn new(
        store: ThemeStore,
        fallback: DesktopTheme,
        preview: Option<DesktopTheme>,
    ) -> Option<Self> {
        let initial = store.read_appearance();
        let mut observed = initial.as_ref().copied().unwrap_or_default();
        let mut read_failed = initial.is_err();
        let theme = preview.or(observed.theme.map(desktop)).unwrap_or(fallback);
        let state = Arc::new(Mutex::new(State {
            theme,
            font_scale: observed.font_scale.unwrap_or_default(),
            error: initial.err().map(|_| ThemeError::Unavailable),
        }));
        let view = state.clone();
        let (send, rx) = mpsc::sync_channel::<Intent>(8);
        std::thread::Builder::new()
            .name("bd-theme-sync".into())
            .spawn(move || {
                loop {
                    match rx.recv_timeout(Duration::from_millis(300)) {
                        Ok(intent) => {
                            let result = match intent {
                                Intent::Theme(theme) => theme
                                    .id()
                                    .parse::<Theme>()
                                    .ok()
                                    .and_then(|theme| store.write(theme).ok()),
                                Intent::FontScale(scale) => store.write_font_scale(scale).ok(),
                            };
                            if result.is_none() {
                                view.lock().unwrap().error = Some(ThemeError::NotSaved);
                                continue;
                            }
                            match store.read_appearance() {
                                Ok(current) => {
                                    let mut state = view.lock().unwrap();
                                    follow(&mut state, observed, current);
                                    // A deliberate write to an already saved value still
                                    // applies it to a process-local palette preview.
                                    match intent {
                                        Intent::Theme(theme)
                                            if current.theme.map(desktop) == Some(theme) =>
                                        {
                                            state.theme = theme
                                        }
                                        Intent::FontScale(scale)
                                            if current.font_scale == Some(scale) =>
                                        {
                                            state.font_scale = scale
                                        }
                                        _ => {}
                                    }
                                    observed = current;
                                    read_failed = false;
                                    state.error = None;
                                }
                                Err(_) => {
                                    read_failed = true;
                                    view.lock().unwrap().error = Some(ThemeError::Unconfirmed);
                                }
                            }
                        }
                        Err(mpsc::RecvTimeoutError::Disconnected) => break,
                        Err(mpsc::RecvTimeoutError::Timeout) => match store.read_appearance() {
                            Ok(current) => {
                                if current != observed || read_failed {
                                    let mut state = view.lock().unwrap();
                                    follow(&mut state, observed, current);
                                    observed = current;
                                    state.error = None;
                                    read_failed = false;
                                }
                            }
                            Err(_) => {
                                read_failed = true;
                                view.lock().unwrap().error = Some(ThemeError::Unavailable);
                            }
                        },
                    }
                }
            })
            .ok()?;
        Some(Self { send, state })
    }
    fn snapshot(&self) -> State {
        self.state.lock().unwrap().clone()
    }
}

/// Product default desktop theme resolved from `bd-theme`.
pub fn product_default_theme() -> DesktopTheme {
    desktop(Theme::PRODUCT_DEFAULT)
}

/// Begin watching the user's shared appearance settings, automatically inheriting
/// the shared product default (`bd_theme::Theme::PRODUCT_DEFAULT`) whenever no
/// explicit user preference has been saved. Missing settings do not create a file.
pub fn start_theme_sync(cx: &mut App) {
    start_theme_sync_with_preview(cx, None);
}

/// Begin watching the user's shared appearance settings with an optional
/// process-local initial palette preview (used by shell, settings, or installer
/// preview surfaces). Subsequent saved theme changes are still followed live.
pub fn start_theme_sync_with_preview(cx: &mut App, preview: Option<DesktopTheme>) {
    if cx.has_global::<Broker>() {
        return;
    }
    let fallback = product_default_theme();
    if let Some(store) = ThemeStore::user() {
        start_theme_sync_with_store(cx, store, fallback, preview);
    } else {
        set_theme(preview.unwrap_or(fallback));
        set_font_scale(FontScale::DEFAULT);
    }
}

/// Attach a specific settings file, allowing isolated application sessions
/// and private regression tests. The host still owns the explicit writes.
pub fn start_theme_sync_with_store(
    cx: &mut App,
    store: ThemeStore,
    fallback: DesktopTheme,
    preview: Option<DesktopTheme>,
) {
    if cx.has_global::<Broker>() {
        return;
    }
    let Some(broker) = Broker::new(store, fallback, preview) else {
        set_theme(preview.unwrap_or(fallback));
        set_font_scale(FontScale::DEFAULT);
        return;
    };
    let mut previous = broker.snapshot();
    set_theme(previous.theme);
    set_font_scale(previous.font_scale);
    cx.set_global(broker);
    cx.spawn(async move |cx| {
        loop {
            cx.background_executor()
                .timer(Duration::from_millis(150))
                .await;
            let keep = cx.update(|app| {
                let Some(broker) = app.try_global::<Broker>() else {
                    return false;
                };
                let current = broker.snapshot();
                if current != previous {
                    set_theme(current.theme);
                    set_font_scale(current.font_scale);
                    app.refresh_windows();
                    // A parked native frame loop needs an explicit one-frame
                    // wake even for a window that is already marked dirty.
                    for handle in app.windows() {
                        let _ = app.update_window(handle, |_, window, _| {
                            window.on_next_frame(|window, _| window.refresh());
                        });
                    }
                    previous = current;
                }
                true
            });
            if !keep {
                break;
            }
        }
    })
    .detach();
}

/// Submit a deliberate palette selection. It is applied when the atomic write
/// succeeds; all watching apps repaint. A full queue never replays a choice.
/// `Ok` means the selection was queued; [`theme_sync_error`] reports a later failure.
pub fn choose_shared_theme(cx: &mut App, theme: DesktopTheme) -> Result<(), ThemeError> {
    submit(cx, Intent::Theme(theme))
}

/// Submit a deliberate UI font-scale selection. It becomes active after a
/// confirmed save and repaints all windows watching the shared appearance.
pub fn choose_shared_font_scale(cx: &mut App, scale: FontScale) -> Result<(), ThemeError> {
    submit(cx, Intent::FontScale(scale))
}

fn submit(cx: &mut App, intent: Intent) -> Result<(), ThemeError> {
    let Some(broker) = cx.try_global::<Broker>() else {
        return Err(ThemeError::NotSyncing);
    };
    broker.send.try_send(intent).map_err(|_| {
        broker.state.lock().unwrap().error = Some(ThemeError::Busy);
        ThemeError::Busy
    })
}

/// Queue the next palette after the displayed one, with the same rules as
/// [`choose_shared_theme`].
pub fn choose_next_shared_theme(cx: &mut App) -> Result<(), ThemeError> {
    choose_shared_theme(cx, active_theme().next())
}
/// Latest settings error while watching; its text contains no private paths or JSON.
pub fn theme_sync_error(cx: &App) -> Option<ThemeError> {
    cx.try_global::<Broker>().and_then(|b| b.snapshot().error)
}

#[cfg(test)]
mod tests {
    use super::*;
    fn until(mut ready: impl FnMut() -> bool) {
        for _ in 0..100 {
            if ready() {
                return;
            }
            std::thread::sleep(Duration::from_millis(20));
        }
        panic!("Theme sync timed out");
    }
    #[test]
    fn product_default_leaves_explicit_preferences_and_preview_intact() {
        let dir = std::env::temp_dir().join(format!("bd-theme-default-{}", std::process::id()));
        std::fs::create_dir(&dir).unwrap();
        let store = ThemeStore::at(dir.join("settings.json"));
        let fallback = product_default_theme();
        assert_eq!(fallback, DesktopTheme::Dragon);
        let broker = Broker::new(store.clone(), fallback, None).unwrap();
        assert_eq!(broker.snapshot().theme, DesktopTheme::Dragon);
        assert!(!store.path().exists());
        store.write(Theme::Dark).unwrap();
        let explicit = Broker::new(store.clone(), fallback, None).unwrap();
        assert_eq!(explicit.snapshot().theme, DesktopTheme::Dark);
        let preview = Broker::new(store.clone(), fallback, Some(DesktopTheme::Light)).unwrap();
        assert_eq!(preview.snapshot().theme, DesktopTheme::Light);
        assert_eq!(store.read().unwrap(), Some(Theme::Dark));
        drop(broker);
        drop(explicit);
        drop(preview);
        std::fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn independent_workers_follow_only_valid_explicit_changes() {
        let dir = std::env::temp_dir().join(format!("bd-theme-broker-{}", std::process::id()));
        std::fs::create_dir(&dir).unwrap();
        let store = ThemeStore::at(dir.join("settings.json"));
        let a = Broker::new(store.clone(), DesktopTheme::Vesper, None).unwrap();
        let b = Broker::new(store.clone(), DesktopTheme::Dawn, None).unwrap();
        assert!(!store.path().exists());
        assert_eq!(a.snapshot().theme, DesktopTheme::Vesper);
        assert_eq!(b.snapshot().theme, DesktopTheme::Dawn);
        a.send.send(Intent::Theme(DesktopTheme::Ocean)).unwrap();
        until(|| b.snapshot().theme == DesktopTheme::Ocean);
        let large = FontScale::new(125).unwrap();
        b.send.send(Intent::FontScale(large)).unwrap();
        until(|| a.snapshot().font_scale == large);
        assert_eq!(a.snapshot().theme, DesktopTheme::Ocean);
        std::fs::write(store.path(), "{broken").unwrap();
        until(|| b.snapshot().error.is_some());
        assert_eq!(b.snapshot().theme, DesktopTheme::Ocean);
        assert_eq!(b.snapshot().font_scale, large);
        b.send.send(Intent::Theme(DesktopTheme::Forest)).unwrap();
        std::thread::sleep(Duration::from_millis(200));
        assert_eq!(b.snapshot().theme, DesktopTheme::Ocean);
        assert_eq!(std::fs::read_to_string(store.path()).unwrap(), "{broken");
        std::fs::write(store.path(), r#"{"theme":"arctic","other":true}"#).unwrap();
        until(|| {
            a.snapshot().theme == DesktopTheme::Arctic && b.snapshot().theme == DesktopTheme::Arctic
        });
        assert_eq!(a.snapshot().font_scale, large);
        assert_eq!(b.snapshot().font_scale, large);
        a.send.send(Intent::FontScale(FontScale::DEFAULT)).unwrap();
        until(|| b.snapshot().font_scale == FontScale::DEFAULT);
        assert_eq!(b.snapshot().theme, DesktopTheme::Arctic);
        drop(a);
        drop(b);
        std::fs::remove_dir_all(dir).unwrap();
    }
}
