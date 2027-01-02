//! Application and window lifecycle, rendering, display, and native surface integration.
//!
//! Owns the native GPUI and `gpui_platform` bootstrap, shutdown policies,
//! validated window specifications, close guards, display queries, Wayland
//! desktop layer surfaces, parent-relative popups, and surface lifecycle helpers.

pub(crate) mod app;
pub(crate) mod display;
pub(crate) mod lifecycle;
pub(crate) mod surface;

pub use app::{
    RuntimeApp, ShutdownPolicy, application, headless_application, install_close_guard,
    is_client_decorated, open_window, open_window_with_guard, spawn_and_activate,
};
pub use display::{
    DisplayInfo, displays, observe_display_changes, primary_display, window_display,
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
