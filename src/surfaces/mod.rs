//! Window chrome, unified headers, continuous work surfaces, contextual islands,
//! anchored popovers and menus, edge sheets, overlays, and immersive presentations.

pub(crate) mod chrome;
pub(crate) mod header;
pub(crate) mod immersive;
pub(crate) mod island;
pub(crate) mod menu;
pub(crate) mod overlay;
pub(crate) mod popover;
pub mod presence;
mod resize;
pub(crate) mod sheet;
pub(crate) mod work_surface;
pub(crate) mod workspace;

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
pub use workspace::{SplitWorkspace, WorkspaceContent, WorkspaceIntent, WorkspaceResize};
