//! Window chrome, continuous work surfaces, contextual islands, and overlays.

pub mod chrome;
pub mod island;
pub mod overlay;
pub mod presence;
pub mod work_surface;

pub use chrome::{
    HEADER_HEIGHT, HeaderMenuState, SIDEBAR_RAIL_WIDTH, activity_rail, divider_h, divider_v,
    drag_spacer, empty_state, header_identity, header_menu_backdrop, header_menu_dropdown,
    header_menu_group_button, header_menu_left, header_window_buttons, menu_value_row, pane_header,
    panel_widths, resize_grips, sidebar_rail, splitter_h, splitter_v, tab_button, titlebar_shell,
    window_frame,
};
pub use island::{Island, IslandAlignment, IslandAnchor, IslandState};
pub use overlay::{modal_backdrop, modal_card};
pub use work_surface::{SurfaceSide, WorkSurface};
