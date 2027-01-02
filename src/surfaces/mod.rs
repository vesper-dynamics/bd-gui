//! Window chrome, unified headers, continuous work surfaces, contextual islands,
//! anchored popovers and menus, edge sheets, overlays, and immersive presentations.

pub mod chrome;
pub mod header;
pub mod immersive;
pub mod island;
pub mod menu;
pub mod overlay;
pub mod popover;
pub mod presence;
mod resize;
pub mod sheet;
pub mod work_surface;
pub mod workspace;

pub use chrome::{
    HEADER_HEIGHT, HeaderMenuState, SIDEBAR_RAIL_WIDTH, activity_rail, divider_h, divider_v,
    drag_spacer, empty_action, empty_state, header_identity, header_menu_backdrop,
    header_menu_dropdown, header_menu_group_button, header_menu_left, header_window_buttons,
    menu_value_row, pane_header, panel_widths, resize_grips, sidebar_rail, splitter_h, splitter_v,
    tab_button, titlebar_shell, window_frame,
};
pub use header::AppHeader;
pub use immersive::ImmersiveSurface;
pub use island::{Island, IslandAlignment, IslandAnchor, IslandState, control_island};
pub use menu::{MenuEntry, MenuItem, PopupMenu, select_field};
pub use overlay::{modal_backdrop, modal_card};
pub use popover::{AnchoredPopover, PopoverPlacement};
pub use sheet::{SheetEdge, SideSheet};
pub use work_surface::{SurfaceSide, WorkSurface};
pub use workspace::{
    SplitAxis, SplitWorkspace, WorkspaceContent, WorkspaceIntent, WorkspaceResize,
};
