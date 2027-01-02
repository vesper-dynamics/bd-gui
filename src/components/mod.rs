//! Reusable controls, inputs, navigation, collections, feedback, monitoring, and media widgets.

pub(crate) mod actions_ui;
pub(crate) mod collections;
pub(crate) mod controls;
#[cfg(feature = "document")]
pub mod document;
pub(crate) mod feedback;
pub(crate) mod header_menu;
pub(crate) mod icons;
pub(crate) mod inputs;
pub(crate) mod interaction;
pub(crate) mod media;
pub(crate) mod media_controls;
pub(crate) mod monitoring;
pub(crate) mod navigation;
pub(crate) mod scrollbar;
pub(crate) mod text_field;
pub(crate) mod tiles;

pub use actions_ui::{
    PresentationMode, segmented_control, switch_control, toolbar, toolbar_divider,
};
pub use collections::{
    SortOrder, TableColumn, VIRTUALIZE_THRESHOLD, data_table, grid_view, tree_row,
    virtual_data_table, virtual_grid, virtual_tree,
};
pub use controls::{
    badge, banner, button, card, kbd, labelled_progress, list_row, pill, progress_bar,
    section_label, segmented_track, status_badge, toggle_row, tool,
};
pub use feedback::{alert_banner, confirm_dialog, status_indicator, tooltip_card};
pub use header_menu::{HeaderMenu, HeaderMenuIntent, attached_header_menu, header_menu_region};
pub use icons::{Icon, IconAssets, icon_button, icon_view};
pub use inputs::{
    ColorSwatch, checkbox_row, color_picker, numeric_input, radio_option, range_slider, search_bar,
};
pub use interaction::{ModalScope, command_menu, shortcut, virtual_list};
pub use media::{
    ThumbnailSlot, TimelineIntent, TimelineMarker, TimelineView, TrackIntent, format_timecode,
    precision_knob, scrubber, thumbnail_strip, time_ruler, timeline, track_header,
    virtual_thumbnail_strip, waveform_view,
};
pub use media_controls::{media_island, transport_button};
pub use monitoring::{
    BarDatum, bar_chart, bar_gauge, level_meter, line_graph, live_metric_card, radial_gauge,
    sparkline,
};
pub use navigation::{PaletteItem, TabItem, action_palette, breadcrumbs, pagination, tab_strip};
pub use scrollbar::{ScrollSource, ScrollbarState, scrollbar, thumb_geometry};
pub use text_field::TextField;
pub use tiles::{Slider, note, slider, tile, tile_title};
