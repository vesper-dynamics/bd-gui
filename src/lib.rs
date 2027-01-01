//! Shared GPUI desktop component, layout, icon, and theming system for Baby Dragon.
#![deny(missing_docs)]

mod a11y_text;
pub mod actions;
pub mod app;
pub mod controls;
#[cfg(feature = "document")]
pub mod document;
pub mod drag;
pub mod header_menu;
pub mod icons;
pub mod interaction;
pub mod island;
pub mod layout;
pub mod media_controls;
pub mod motion;
pub mod overlay;
pub mod presence;
pub mod scrollbar;
pub mod surface;
pub mod text_field;
pub mod text_model;
pub mod theme;
pub mod theme_sync;
pub mod tiles;
pub mod ui;
pub mod work_surface;

pub use actions::{ActionAvailability, action_button, keyboard_group};
pub use app::{
    apply_transparent_background, headless_application, open_standard_window, run_standard_window,
};
pub use bd_theme::{Role, settings::FontScale};
pub use bd_ui::{Choice, Focus, Tree, command, model};
pub use controls::{
    ButtonVariant, badge, banner, button, button_variant, card, col, kbd, labelled_progress,
    list_row, pill, progress_bar, progress_fraction, row, section_label, segmented_track,
    select_button, status_badge, toggle_row, tool,
};
pub use header_menu::{HeaderMenuIntent, header_menu_region};
pub use icons::{Icon, IconAssets, icon_button, icon_view};
pub use island::{Island, IslandAnchor, IslandState};
pub use layout::{
    HEADER_HEIGHT, HeaderMenuState, SIDEBAR_RAIL_WIDTH, activity_rail, divider_h, divider_v,
    drag_spacer, empty_state, header_identity, header_menu_backdrop, header_menu_dropdown,
    header_menu_group_button, header_menu_left, header_window_buttons, menu_value_row, pane_header,
    panel_widths, resize_grips, sidebar_rail, splitter_h, splitter_v, tab_button, titlebar_shell,
    window_frame,
};
pub use overlay::{modal_backdrop, modal_card};
pub use surface::{
    AppWindowSpec, Corner, DesktopRole, DesktopSurface, Edge, FrameStyle, LogicalSize,
    PopupDirection, PopupInput, SurfaceError, popup_options,
};
pub use text_field::TextField;
pub use text_model::{TextBuffer, TextError};
pub use theme::{
    Density, DesktopTheme, Palette, Shape, TypeScale, active_density, active_font_scale,
    active_theme, canvas_bg, color, palette, scale_font, set_density, set_theme,
};
pub use theme_sync::{
    choose_shared_font_scale, choose_shared_theme, product_default_theme, start_theme_sync,
    start_theme_sync_with_preview, theme_sync_error,
};
pub use tiles::{note, slider, tile, tile_title};
pub use ui::prelude;
pub use work_surface::{SurfaceSide, WorkSurface};

use gpui::{App, Bounds, WindowBounds, WindowOptions, px, size};

/// Native application with the Linux window backends and Material Symbols assets enabled.
pub fn application() -> gpui::Application {
    gpui_platform::application().with_assets(IconAssets)
}

/// Center the initial window and leave resizing to the desktop.
pub fn window_options(cx: &App) -> WindowOptions {
    WindowOptions {
        window_bounds: Some(WindowBounds::Windowed(Bounds::centered(
            None,
            size(px(1240.), px(760.)),
            cx,
        ))),
        window_min_size: Some(size(px(480.), px(400.))),
        ..Default::default()
    }
}

/// Request a host-drawn title strip on Linux. Check the negotiated decorations
/// before drawing controls. Other platforms retain their native frame.
pub fn client_window(cx: &App) -> WindowOptions {
    let options = window_options(cx);
    #[cfg(target_os = "linux")]
    let options = WindowOptions {
        window_decorations: Some(gpui::WindowDecorations::Client),
        ..options
    };
    options
}

#[cfg(test)]
mod tests {
    use super::*;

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
