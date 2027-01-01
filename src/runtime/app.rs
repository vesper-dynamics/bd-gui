//! Application and standard window lifecycle helpers for `bd-gui` consumers.
use crate::{
    AppWindowSpec, IconAssets, SurfaceError,
    appearance::sync::start_theme_sync,
    primitives::ui::{
        App, AppContext, Application, Bounds, Render, Task, Window, WindowBounds, WindowHandle,
        WindowOptions, px, size,
    },
};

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

/// Open a standard application window using `AppWindowSpec::standard`, setting its
/// title and optional Linux transparent background.
pub fn open_standard_window<V: Render + 'static>(
    cx: &mut App,
    app_id: &str,
    title: impl Into<String>,
    transparent: bool,
    build: impl FnOnce(&mut Window, &mut gpui::Context<V>) -> V + 'static,
) -> Result<Task<gpui::Result<WindowHandle<V>>>, SurfaceError> {
    let spec = AppWindowSpec::standard(app_id)?;
    let mut options = spec.options(cx, None);
    if transparent {
        apply_transparent_background(&mut options);
    }
    let title = title.into();
    Ok(cx.open_window(options, move |window, cx| {
        window.set_window_title(&title);
        cx.new(|cx| build(window, cx))
    }))
}

/// Launch a standard single-window graphical application with automatic theme
/// inheritance, native icon assets, window activation, and quit-on-close.
pub fn run_standard_window<V: Render + 'static>(
    app_id: &'static str,
    title: &'static str,
    transparent: bool,
    build: impl FnOnce(&mut Window, &mut gpui::Context<V>) -> V + 'static,
) {
    crate::application().run(move |cx: &mut App| {
        cx.on_window_closed(|cx, _| cx.quit()).detach();
        start_theme_sync(cx);
        let opened = match open_standard_window(cx, app_id, title, transparent, build) {
            Ok(task) => task,
            Err(error) => {
                eprintln!("Cannot open {title}: {error}");
                cx.quit();
                return;
            }
        };
        cx.spawn(async move |cx| match opened.await {
            Ok(_) => {
                cx.update(|cx| cx.activate(true));
            }
            Err(error) => {
                eprintln!("Cannot open {title}: {error}");
                cx.update(|cx| cx.quit());
            }
        })
        .detach();
    });
}
