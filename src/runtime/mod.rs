//! Application and window lifecycle, rendering, display, and native surface integration.
//!
//! Owns the native GPUI and `gpui_platform` bootstrap, shutdown policies,
//! validated window specifications, close guards, display queries, Wayland
//! desktop layer surfaces, parent-relative popups, and surface lifecycle helpers.

pub mod app;
pub mod display;
pub mod lifecycle;
pub mod surface;

pub use app::{
    RuntimeApp, ShutdownPolicy, application, apply_transparent_background, client_window,
    headless_application, install_close_guard, is_fullscreen, open_standard_window, open_window,
    open_window_with_guard, run_standard_window, spawn_and_activate, toggle_fullscreen,
    window_options,
};
pub use display::{
    DisplayInfo, displays, observe_display_changes, primary_display, window_display,
    window_scale_factor,
};
pub use gpui::DisplayId;
pub use lifecycle::{
    after_painted, close_surface, dismiss_surface, focus_surface, is_surface_open,
    set_input_bounds, set_pass_through, toggle_surface,
};
pub use surface::{
    AppWindowSpec, Corner, DesktopRole, DesktopSurface, Edge, FrameStyle, LayerKeyboard,
    LayerMargins, LogicalSize, PopupDirection, PopupInput, SurfaceError, popup_options,
};
