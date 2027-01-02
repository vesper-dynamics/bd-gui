//! Window chrome, unified headers, continuous work surfaces, contextual islands,
//! anchored popovers, edge sheets, overlays, and immersive presentations.

pub mod chrome;
pub mod header;
pub mod immersive;
pub mod island;
pub mod overlay;
pub mod presence;
pub mod sheet;
pub mod work_surface;
pub mod workspace;

pub use chrome::{
    HEADER_HEIGHT, HeaderMenuState, SIDEBAR_RAIL_WIDTH, activity_rail, divider_h, divider_v,
    drag_spacer, empty_state, header_identity, header_menu_backdrop, header_menu_dropdown,
    header_menu_group_button, header_menu_left, header_window_buttons, menu_value_row, pane_header,
    panel_widths, resize_grips, sidebar_rail, splitter_h, splitter_v, tab_button, titlebar_shell,
    window_frame,
};
pub use header::AppHeader;
pub use immersive::ImmersiveSurface;
pub use island::{Island, IslandAlignment, IslandAnchor, IslandState, control_island};
pub use overlay::{modal_backdrop, modal_card};
pub use sheet::{AnchoredPopover, PopoverAnchor, SheetEdge, SideSheet};
pub use work_surface::{SurfaceSide, WorkSurface};
pub use workspace::{SplitAxis, SplitWorkspace, WorkspaceIntent};
