//! Application and window lifecycle helpers for `bd-gui` consumers.
use crate::{
    AppWindowSpec, DesktopTheme, IconAssets,
    appearance::{start_theme_sync, start_theme_sync_with_preview},
    primitives::ui::{
        App, AppContext, Application, Context, Decorations, Entity, QuitMode, Render, SharedString,
        Task, Window, WindowHandle,
    },
};

/// How an application reacts when windows close.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ShutdownPolicy {
    /// Quit as soon as any window closes (standard single-window applications).
    SingleWindow,
    /// Quit once the last open window closes (multi-window applications).
    WhenAllWindowsClosed,
    /// Leave shutdown entirely to the host (`QuitMode::Explicit`, e.g. surface handoffs).
    Explicit,
}

/// Configured native application launcher with shared theme inheritance and shutdown policy.
#[derive(Debug, Clone, Copy)]
pub struct RuntimeApp {
    headless: bool,
    shutdown: ShutdownPolicy,
    theme_sync: bool,
    theme_preview: Option<DesktopTheme>,
}

impl Default for RuntimeApp {
    fn default() -> Self {
        Self::new()
    }
}

impl RuntimeApp {
    /// Standard desktop application: windowed, single-window shutdown, live theme inheritance.
    pub const fn new() -> Self {
        Self {
            headless: false,
            shutdown: ShutdownPolicy::SingleWindow,
            theme_sync: true,
            theme_preview: None,
        }
    }

    /// Run on the private headless platform instead of connecting to a display server.
    pub const fn with_headless(mut self, headless: bool) -> Self {
        self.headless = headless;
        self
    }

    /// Select the shutdown policy for this application.
    pub const fn with_shutdown(mut self, shutdown: ShutdownPolicy) -> Self {
        self.shutdown = shutdown;
        self
    }

    /// Enable or disable automatic `bd-theme` synchronization on startup (enabled by default).
    pub const fn with_theme_sync(mut self, enabled: bool) -> Self {
        self.theme_sync = enabled;
        self
    }

    /// Start theme synchronization with a process-local initial preview theme.
    pub const fn with_theme_preview(mut self, preview: DesktopTheme) -> Self {
        self.theme_sync = true;
        self.theme_preview = Some(preview);
        self
    }

    /// Launch the application, installing the shutdown policy and theme sync before running `setup`.
    pub fn run(self, setup: impl FnOnce(&mut App) + 'static) {
        let app = if self.headless {
            headless_application()
        } else {
            application()
        };
        app.run(move |cx: &mut App| {
            match self.shutdown {
                ShutdownPolicy::SingleWindow => {
                    cx.on_window_closed(|cx, _| cx.quit()).detach();
                }
                ShutdownPolicy::WhenAllWindowsClosed => {
                    cx.on_window_closed(|cx, _| {
                        if cx.windows().is_empty() {
                            cx.quit();
                        }
                    })
                    .detach();
                }
                ShutdownPolicy::Explicit => {
                    cx.set_quit_mode(QuitMode::Explicit);
                }
            }
            if self.theme_sync {
                match self.theme_preview {
                    Some(preview) => start_theme_sync_with_preview(cx, Some(preview)),
                    None => start_theme_sync(cx),
                }
            }
            setup(cx);
        });
    }

    /// Launch the application with one window from `spec` and activate it. Reports to
    /// standard error and quits if the window cannot be opened.
    pub fn run_window<V: Render + 'static>(
        self,
        spec: AppWindowSpec,
        build: impl FnOnce(&mut Window, &mut Context<V>) -> V + 'static,
    ) {
        self.run(move |cx| {
            let label = spec.label().to_owned();
            let opening = open_window(cx, &spec, build);
            spawn_and_activate(cx, opening, label);
        });
    }
}

/// Native application with the Linux window backends and Material Symbols assets enabled.
pub fn application() -> Application {
    gpui_platform::application().with_assets(IconAssets)
}

/// Native headless application with embedded Material Symbols assets enabled.
/// Used by `--headless-check` smoke tests without requiring a display server.
pub fn headless_application() -> Application {
    gpui_platform::headless().with_assets(IconAssets)
}

/// Install a close guard on `window` backed by a weak reference to `entity`.
/// Returning `false` vetoes the window close.
pub fn install_close_guard<V: 'static>(
    window: &mut Window,
    entity: &Entity<V>,
    cx: &mut App,
    can_close: impl Fn(&mut V, &mut Window, &mut Context<V>) -> bool + 'static,
) {
    let weak = entity.downgrade();
    window.on_window_should_close(cx, move |window, cx| {
        weak.update(cx, |view, cx| can_close(view, window, cx))
            .unwrap_or(true)
    });
}

/// Open a primary or secondary window from a validated [`AppWindowSpec`].
pub fn open_window<V: Render + 'static>(
    cx: &mut App,
    spec: &AppWindowSpec,
    build: impl FnOnce(&mut Window, &mut Context<V>) -> V + 'static,
) -> Task<gpui::Result<WindowHandle<V>>> {
    let options = spec.options(cx);
    let title = spec.title().map(str::to_owned);
    cx.open_window(options, move |window, cx| {
        if let Some(title) = title {
            window.set_window_title(&title);
        }
        cx.new(|cx| build(window, cx))
    })
}

/// Open a window from a validated [`AppWindowSpec`] and install a close guard on its view.
pub fn open_window_with_guard<V: Render + 'static>(
    cx: &mut App,
    spec: &AppWindowSpec,
    build: impl FnOnce(&mut Window, &mut Context<V>) -> V + 'static,
    can_close: impl Fn(&mut V, &mut Window, &mut Context<V>) -> bool + 'static,
) -> Task<gpui::Result<WindowHandle<V>>> {
    let options = spec.options(cx);
    let title = spec.title().map(str::to_owned);
    cx.open_window(options, move |window, cx| {
        if let Some(title) = title {
            window.set_window_title(&title);
        }
        let entity = cx.new(|cx| build(window, cx));
        install_close_guard(window, &entity, cx, can_close);
        entity
    })
}

/// Await a window-open task, activate the application on success, or log and quit on failure.
pub fn spawn_and_activate<V: Render + 'static>(
    cx: &mut App,
    opening: Task<gpui::Result<WindowHandle<V>>>,
    label: impl Into<SharedString>,
) {
    let label = label.into();
    cx.spawn(async move |cx| match opening.await {
        Ok(_) => {
            cx.update(|cx| cx.activate(true));
        }
        Err(error) => {
            eprintln!("Cannot open {label}: {error}");
            cx.update(|cx| cx.quit());
        }
    })
    .detach();
}

/// Whether the compositor left `window` to draw its own frame. The negotiated result can
/// differ from the requested [`FrameStyle`](super::FrameStyle), so check it before
/// drawing a drag area, window buttons or resize grips.
pub fn is_client_decorated(window: &Window) -> bool {
    matches!(window.window_decorations(), Decorations::Client { .. })
}
