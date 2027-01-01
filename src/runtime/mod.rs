//! Application and window lifecycle, rendering, and platform integration.
//!
//! Owns the native GPUI and `gpui_platform` bootstrap, standard window helpers,
//! validated window specifications, Wayland desktop layer surfaces, and
//! parent-relative popup options.

pub mod app;
pub mod surface;

pub use app::{
    application, apply_transparent_background, client_window, headless_application,
    open_standard_window, run_standard_window, window_options,
};
pub use surface::{
    AppWindowSpec, Corner, DesktopRole, DesktopSurface, Edge, FrameStyle, LogicalSize,
    PopupDirection, PopupInput, SurfaceError, popup_options,
};
