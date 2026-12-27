//! Explicit shared theme persistence and live reload. A dedicated bounded worker
//! serializes write intents and watches settings; rendering never reads files.
use crate::{DesktopTheme, active_theme, set_theme};
use bd_theme::{Theme, settings::ThemeStore};
use gpui::{App, AppContext, Global};
use std::{
    sync::{Arc, Mutex, mpsc},
    time::Duration,
};

#[derive(Clone, Debug, PartialEq, Eq)]
struct State {
    theme: DesktopTheme,
    error: Option<String>,
}
struct Broker {
    send: mpsc::SyncSender<DesktopTheme>,
    state: Arc<Mutex<State>>,
}
impl Global for Broker {}
fn desktop(theme: Theme) -> DesktopTheme {
    DesktopTheme::from_id(theme.name()).unwrap_or_default()
}
impl Broker {
    fn new(
        store: ThemeStore,
        fallback: DesktopTheme,
        preview: Option<DesktopTheme>,
    ) -> Option<Self> {
        let initial = store.read();
        let mut observed = initial.as_ref().ok().copied().flatten();
        let mut read_failed = initial.is_err();
        let theme = preview.or(observed.map(desktop)).unwrap_or(fallback);
        let state = Arc::new(Mutex::new(State {
            theme,
            error: initial
                .err()
                .map(|_| "Shared theme settings invalid or unavailable".into()),
        }));
        let view = state.clone();
        let (send, rx) = mpsc::sync_channel::<DesktopTheme>(8);
        std::thread::Builder::new()
            .name("bd-theme-sync".into())
            .spawn(move || {
                loop {
                    match rx.recv_timeout(Duration::from_millis(300)) {
                        Ok(theme) => {
                            let result = theme
                                .id()
                                .parse::<Theme>()
                                .ok()
                                .and_then(|t| store.write(t).ok().map(|_| t));
                            let mut s = view.lock().unwrap();
                            match result {
                                Some(t) => {
                                    observed = Some(t);
                                    read_failed = false;
                                    s.theme = theme;
                                    s.error = None;
                                }
                                None => {
                                    s.error =
                                        Some("Theme not saved; settings busy or invalid".into())
                                }
                            }
                        }
                        Err(mpsc::RecvTimeoutError::Disconnected) => break,
                        Err(mpsc::RecvTimeoutError::Timeout) => match store.read() {
                            Ok(current) => {
                                // Deletion or an empty file is not an instruction to
                                // reset the user's active appearance.
                                if current != observed || read_failed {
                                    let mut s = view.lock().unwrap();
                                    if current != observed
                                        && let Some(t) = current
                                    {
                                        s.theme = desktop(t);
                                    }
                                    observed = current;
                                    s.error = None;
                                    read_failed = false;
                                }
                            }
                            Err(_) => {
                                read_failed = true;
                                view.lock().unwrap().error =
                                    Some("Shared theme settings invalid or unavailable".into());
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

/// Begin watching the user's shared settings file. Missing settings do not
/// create a file or reset a local default. An explicit preview only changes
/// this process initially; the next shared palette change is still followed.
pub fn start_theme_sync(cx: &mut App, fallback: DesktopTheme, preview: Option<DesktopTheme>) {
    if cx.has_global::<Broker>() {
        return;
    }
    if let Some(store) = ThemeStore::user() {
        start_with_store(cx, store, fallback, preview);
    } else {
        set_theme(preview.unwrap_or(fallback));
    }
}

/// Attach a specific settings file, allowing isolated application sessions
/// and private regression tests. The host still owns the explicit writes.
pub fn start_with_store(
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
        return;
    };
    let mut previous = broker.snapshot();
    set_theme(previous.theme);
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
pub fn choose_shared_theme(cx: &mut App, theme: DesktopTheme) -> bool {
    let Some(broker) = cx.try_global::<Broker>() else {
        return false;
    };
    if broker.send.try_send(theme).is_ok() {
        true
    } else {
        broker.state.lock().unwrap().error = Some("Theme selection busy; try again".into());
        false
    }
}

/// Cycle the actively displayed palette, rather than stale per-window state.
pub fn choose_next_shared_theme(cx: &mut App) -> bool {
    choose_shared_theme(cx, active_theme().next())
}

/// Latest displayable settings error; does not contain private paths or JSON.
pub fn theme_sync_error(cx: &App) -> Option<String> {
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
    fn independent_workers_follow_only_valid_explicit_changes() {
        let dir = std::env::temp_dir().join(format!("bd-theme-broker-{}", std::process::id()));
        std::fs::create_dir(&dir).unwrap();
        let store = ThemeStore::at(dir.join("settings.json"));
        let a = Broker::new(store.clone(), DesktopTheme::Vesper, None).unwrap();
        let b = Broker::new(store.clone(), DesktopTheme::Dawn, None).unwrap();
        assert!(!store.path().exists());
        assert_eq!(a.snapshot().theme, DesktopTheme::Vesper);
        assert_eq!(b.snapshot().theme, DesktopTheme::Dawn);
        a.send.send(DesktopTheme::Ocean).unwrap();
        until(|| b.snapshot().theme == DesktopTheme::Ocean);
        std::fs::write(store.path(), "{broken").unwrap();
        until(|| b.snapshot().error.is_some());
        assert_eq!(b.snapshot().theme, DesktopTheme::Ocean);
        b.send.send(DesktopTheme::Forest).unwrap();
        std::thread::sleep(Duration::from_millis(200));
        assert_eq!(b.snapshot().theme, DesktopTheme::Ocean);
        assert_eq!(std::fs::read_to_string(store.path()).unwrap(), "{broken");
        std::fs::write(store.path(), r#"{"theme":"arctic","other":true}"#).unwrap();
        until(|| {
            a.snapshot().theme == DesktopTheme::Arctic && b.snapshot().theme == DesktopTheme::Arctic
        });
        drop(a);
        drop(b);
        std::fs::remove_dir_all(dir).unwrap();
    }
}
