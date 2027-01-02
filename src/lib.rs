//! Native graphical interface kit for Baby Dragon.
//!
//! `bd-gui` is organized into six areas:
//! - [`runtime`]: application and window lifecycle, rendering, and platform integration.
//! - [`primitives`]: layout, drawing, text, images, input, and focus.
//! - [`components`]: reusable controls, fields, lists, menus, icons, and widgets.
//! - [`surfaces`]: window chrome, continuous work surfaces, contextual islands, and overlays.
//! - [`motion`]: shared animation, transitions, and retargeting.
//! - [`appearance`]: semantic styling and inherited `bd-theme` appearance.
//!
//! Existing top-level module paths and flat root exports are re-exported for
//! consumer compatibility.
#![deny(missing_docs)]

pub mod appearance;
pub mod components;
pub mod motion;
pub mod primitives;
pub mod runtime;
pub mod surfaces;

// Compatibility module aliases preserving existing consumer paths.
pub use appearance::{sync as theme_sync, theme};
#[cfg(feature = "document")]
pub use components::document;
pub use components::{
    controls, header_menu, icons, interaction, media_controls, scrollbar, text_field, tiles,
};
pub use primitives::{actions, drag, text_model, ui};
pub use runtime::{app, surface};
pub use surfaces::{chrome as layout, island, overlay, presence, work_surface};

// Flat root re-exports for ergonomic imports and consumer compatibility.
pub use appearance::{
    BorderRole, BorderStyle, ControlState, ControlTone, Density, DesktopTheme, Elevation,
    ElevationStyle, FontScale, InteractionState, Palette, Role, Shape, Space, StateStyle,
    SurfaceRole, SurfaceTokens, TextRole, TextStyle, TypeScale, active_density, active_font_scale,
    active_theme, apply_elevation, apply_state, apply_surface, apply_text, border_style, canvas_bg,
    choose_shared_font_scale, choose_shared_theme, color, contrast_ratio, control_state_style,
    elevation_style, palette, product_default_theme, scale_font, set_density, set_theme,
    start_theme_sync, start_theme_sync_with_preview, surface_tokens, text_style, theme_sync_error,
};
pub use components::{
    BarDatum, ButtonVariant, ColorSwatch, HeaderMenu, HeaderMenuIntent, Icon, IconAssets,
    PaletteItem, PresentationMode, RulerTick, ScrollBarAxis, ScrollbarState, SortOrder, TabItem,
    TableColumn, TextField, ThumbnailSlot, TimelineIntent, TimelineMarker, TimelineView,
    TrackIntent, VIRTUALIZE_THRESHOLD, action_palette, alert_banner, attached_header_menu, badge,
    banner, bar_chart, bar_gauge, breadcrumbs, button, button_variant, card, checkbox_row,
    clamp_page, clamp_range, col, color_picker, confirm_dialog, data_table, downsample_peaks,
    downsample_series, format_timecode, grid_row_count, grid_view, header_menu_region, icon_button,
    icon_view, kbd, labelled_progress, level_meter, line_graph, list_row, live_metric_card,
    normalize_sample, note, numeric_input, pagination, pill, precision_knob, progress_bar,
    progress_fraction, radial_gauge, radio_option, range_slider, render_scroll_bar,
    render_scrollbar, row, ruler_ticks, scrubber, search_bar, section_label, segmented_control,
    segmented_track, select_button, shift_range, should_virtualize, slider, sparkline,
    status_badge, status_indicator, step_numeric, step_parameter, switch_control, tab_strip,
    thumb_geometry, thumbnail_strip, tile, tile_title, time_ruler, timeline, toggle_row, tool,
    toolbar, toolbar_divider, tooltip_card, track_header, tree_row, update_closest_handle,
    virtual_data_table, virtual_grid, virtual_thumbnail_strip, virtual_tree,
    visible_thumbnail_range, waveform_view, wheel_scroll_delta,
};
pub use primitives::{
    ActionAvailability, AnchorBounds, Choice, DRAG_THRESHOLD_PX, DragThreshold, Focus,
    FocusDirection, FocusReturn, LinearTrack, ScrollAxis, ScrollPosition, SizeClass, TextBuffer,
    TextError, TrackAxis, Tree, action_button, center, clamp_extent, clamp_scroll_offset, clipped,
    cluster, command, focus_ring, focusable_region, graphic_image, has_primary_modifier,
    icon_glyph, is_activate_key, is_escape, keyboard_group, model, paint_rounded_rect, paint_rule,
    prelude, region, scroll_area, scroll_fraction, scroll_to_y, spacer, split_proportion, stack,
    tab_direction, wheel_step,
};
pub use runtime::{
    AppWindowSpec, Corner, DesktopRole, DesktopSurface, DisplayId, DisplayInfo, Edge, FrameStyle,
    LayerKeyboard, LayerMargins, LogicalSize, PopupDirection, PopupInput, RuntimeApp,
    ShutdownPolicy, SurfaceError, after_painted, application, apply_transparent_background,
    client_window, close_surface, dismiss_surface, displays, focus_surface, headless_application,
    install_close_guard, is_fullscreen, is_surface_open, observe_display_changes,
    open_standard_window, open_window, open_window_with_guard, popup_options, primary_display,
    run_standard_window, set_input_bounds, set_pass_through, spawn_and_activate, toggle_fullscreen,
    toggle_surface, window_display, window_options, window_scale_factor,
};
pub use surfaces::{
    AnchoredPopover, AppHeader, HEADER_HEIGHT, HeaderMenuState, ImmersiveSurface, Island,
    IslandAlignment, IslandAnchor, IslandState, MenuEntry, MenuItem, PopoverPlacement, PopupMenu,
    SIDEBAR_RAIL_WIDTH, SheetEdge, SideSheet, SplitAxis, SplitWorkspace, SurfaceSide, WorkSurface,
    WorkspaceContent, WorkspaceIntent, WorkspaceResize, activity_rail, control_island, divider_h,
    divider_v, drag_spacer, empty_action, empty_state, header_identity, header_menu_backdrop,
    header_menu_dropdown, header_menu_group_button, header_menu_left, header_window_buttons,
    menu_value_row, modal_backdrop, modal_card, pane_header, panel_widths, resize_grips,
    select_field, sidebar_rail, splitter_h, splitter_v, tab_button, titlebar_shell, window_frame,
};

#[cfg(test)]
mod tests {
    use super::*;
    use crate::primitives::ui::px;

    #[test]
    fn shrinking_preserves_center_and_never_opens_a_hidden_panel() {
        for width in 480..1600 {
            let (l, r) = panel_widths(width as f32, 320., Some(260.), Some(490.));
            assert!(l + r <= width as f32 - 320.);
            assert!(l == 0. || l >= 160.);
            assert!(r == 0. || r >= 280.);
        }
        assert_eq!(panel_widths(800., 320., None, Some(450.)), (0., 450.));
        assert_eq!(
            panel_widths(f32::NAN, 320., Some(260.), Some(450.)),
            (0., 0.)
        );
        assert_eq!(
            panel_widths(800., 320., Some(f32::NAN), Some(450.)),
            (0., 450.)
        );
        assert_eq!(progress_fraction(f32::NAN), 0.);
        assert_eq!(progress_fraction(2.), 1.);
    }

    #[test]
    fn desktop_themes_resolve_all_roles_and_icons_stay_in_bounds() {
        for theme in DesktopTheme::ALL {
            let p = theme.palette();
            assert_ne!(p.panel, p.body);
            assert_eq!(theme.color(Role::Accent), p.accent);
        }
        use gpui::AssetSource;
        for icon in Icon::ALL {
            let bytes = IconAssets
                .load(icon.asset_path())
                .unwrap()
                .expect("embedded Material Symbol SVG must exist");
            assert!(bytes.starts_with(b"<svg"));
        }
        assert_eq!(IconAssets.list("").unwrap().len(), Icon::ALL.len());
        assert_eq!(IconAssets.list("icons/baby-dragon").unwrap().len(), 7);
        assert_eq!(header_menu_left(0), px(8.));
        assert_eq!(header_menu_left(1), px(44.));
        let mut menu = HeaderMenuState::default();
        assert!(!menu.is_expanded());
        menu.toggle();
        assert!(menu.is_expanded());
        assert_eq!(menu.active_group, None);
        menu.hover_group(1);
        assert_eq!(menu.active_group, None);
        menu.toggle_group(0);
        assert_eq!(menu.active_group, Some(0));
        menu.hover_group(1);
        assert_eq!(menu.active_group, Some(1));
        menu.dismiss();
        assert!(!menu.is_expanded());
        assert_eq!(menu.active_group, None);
    }
}
