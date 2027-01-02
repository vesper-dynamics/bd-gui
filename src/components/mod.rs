//! Reusable controls, inputs, navigation, collections, feedback, monitoring, and media widgets.

pub mod actions_ui;
pub mod collections;
pub mod controls;
#[cfg(feature = "document")]
pub mod document;
pub mod feedback;
pub mod header_menu;
pub mod icons;
pub mod inputs;
pub mod interaction;
pub mod media;
pub mod media_controls;
pub mod monitoring;
pub mod navigation;
pub mod scrollbar;
pub mod text_field;
pub mod tiles;

pub use actions_ui::{
    PresentationMode, segmented_control, switch_control, toolbar, toolbar_divider,
};
pub use collections::{
    SortOrder, TableColumn, VIRTUALIZE_THRESHOLD, data_table, grid_row_count, grid_view,
    should_virtualize, tree_row, virtual_data_table, virtual_grid, virtual_tree,
};
pub use controls::{
    ButtonVariant, badge, banner, button, button_variant, card, col, kbd, labelled_progress,
    list_row, pill, progress_bar, progress_fraction, row, section_label, segmented_track,
    select_button, status_badge, toggle_row, tool,
};
pub use feedback::{alert_banner, confirm_dialog, status_indicator, tooltip_card};
pub use header_menu::{HeaderMenu, HeaderMenuIntent, attached_header_menu, header_menu_region};
pub use icons::{Icon, IconAssets, icon_button, icon_view};
pub use inputs::{
    ColorSwatch, checkbox_row, clamp_range, color_picker, numeric_input, radio_option,
    range_slider, search_bar, shift_range, step_numeric, update_closest_handle,
};
pub use media::{
    RulerTick, ThumbnailSlot, TimelineIntent, TimelineMarker, TimelineView, TrackIntent,
    downsample_peaks, format_timecode, precision_knob, ruler_ticks, scrubber, step_parameter,
    thumbnail_strip, time_ruler, timeline, track_header, virtual_thumbnail_strip,
    visible_thumbnail_range, waveform_view,
};
pub use monitoring::{
    BarDatum, bar_chart, bar_gauge, downsample_series, level_meter, line_graph, live_metric_card,
    normalize_sample, radial_gauge, sparkline,
};
pub use navigation::{
    PaletteItem, TabItem, action_palette, breadcrumbs, clamp_page, pagination, tab_strip,
};
pub use scrollbar::{
    ScrollBarAxis, ScrollbarState, render_scroll_bar, render_scrollbar, thumb_geometry,
    wheel_scroll_delta,
};
pub use text_field::TextField;
pub use tiles::{note, slider, tile, tile_title};
