//! Application and window lifecycle helpers for `bd-gui` consumers.
use crate::{
    AppWindowSpec, DesktopTheme, IconAssets, SurfaceError,
    appearance::sync::{start_theme_sync, start_theme_sync_with_preview},
    primitives::ui::{
        App, AppContext, Application, Bounds, Context, Entity, QuitMode, Render, Task, Window,
        WindowBounds, WindowHandle, WindowOptions, px, size,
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
    pub const fn headless(mut self, headless: bool) -> Self {
        self.headless = headless;
        self
    }

    /// Select the shutdown policy for this application.
    pub const fn shutdown(mut self, shutdown: ShutdownPolicy) -> Self {
        self.shutdown = shutdown;
        self
    }

    /// Enable or disable automatic `bd-theme` synchronization on startup (enabled by default).
    pub const fn theme_sync(mut self, enabled: bool) -> Self {
        self.theme_sync = enabled;
        self
    }

    /// Start theme synchronization with a process-local initial preview theme.
    pub const fn theme_preview(mut self, preview: DesktopTheme) -> Self {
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
}

/// Native application with the Linux window backends and Material Symbols assets enabled.
pub fn application() -> Application {
    gpui_platform::application().with_assets(IconAssets)
}

/// Center the initial window and leave resizing to the desktop.
pub fn window_options(cx: &App) -> WindowOptions {
    WindowOptions {
        window_bounds: Some(WindowBounds::Windowed(Bounds::centered(
            None,
            size(px(1240.), px(760.)),
            cx,
        ))),
        window_min_size: Some(size(px(480.), px(400.))),
        ..Default::default()
    }
}

/// Request a host-drawn title strip on Linux. Check the negotiated decorations
/// before drawing controls. Other platforms retain their native frame.
pub fn client_window(cx: &App) -> WindowOptions {
    let options = window_options(cx);
    #[cfg(target_os = "linux")]
    let options = WindowOptions {
        window_decorations: Some(gpui::WindowDecorations::Client),
        ..options
    };
    options
}

/// Native headless application with embedded Material Symbols assets enabled.
/// Used by `--headless-check` smoke tests without requiring a display server.
pub fn headless_application() -> Application {
    gpui_platform::headless().with_assets(IconAssets)
}

/// Enable transparent window background on Linux for client-decorated rounded frames.
pub fn apply_transparent_background(options: &mut WindowOptions) {
    #[cfg(target_os = "linux")]
    {
        options.window_background = gpui::WindowBackgroundAppearance::Transparent;
    }
    #[cfg(not(target_os = "linux"))]
    let _ = options;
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
    let options = spec.options(cx, None);
    let title = spec.title_str().map(str::to_owned);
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
    let options = spec.options(cx, None);
    let title = spec.title_str().map(str::to_owned);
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
    label: &'static str,
) {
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

/// Whether `window` is currently fullscreen.
pub fn is_fullscreen(window: &Window) -> bool {
    window.is_fullscreen()
}

/// Toggle fullscreen presentation for `window`.
pub fn toggle_fullscreen(window: &mut Window) {
    window.toggle_fullscreen();
}

/// Open a standard application window using `AppWindowSpec::standard`, setting its
/// title and optional Linux transparent background.
pub fn open_standard_window<V: Render + 'static>(
    cx: &mut App,
    app_id: &str,
    title: impl Into<String>,
    transparent: bool,
    build: impl FnOnce(&mut Window, &mut gpui::Context<V>) -> V + 'static,
) -> Result<Task<gpui::Result<WindowHandle<V>>>, SurfaceError> {
    let spec = AppWindowSpec::standard(app_id)?
        .title(title)
        .transparent(transparent);
    Ok(open_window(cx, &spec, build))
}

/// Launch a standard single-window graphical application with automatic theme
/// inheritance, native icon assets, window activation, and quit-on-close.
pub fn run_standard_window<V: Render + 'static>(
    app_id: &'static str,
    title: &'static str,
    transparent: bool,
    build: impl FnOnce(&mut Window, &mut gpui::Context<V>) -> V + 'static,
) {
    RuntimeApp::new().run(move |cx: &mut App| {
        let opened = match open_standard_window(cx, app_id, title, transparent, build) {
            Ok(task) => task,
            Err(error) => {
                eprintln!("Cannot open {title}: {error}");
                cx.quit();
                return;
            }
        };
        spawn_and_activate(cx, opened, title);
    });
}
