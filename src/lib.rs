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
//! Every item is available from its area and directly from the crate root. Names that
//! need context stay in their own module: [`ui`] (GPUI composition types), [`motion`],
//! [`presence`], [`drag`], [`runtime`], `document`, and the renderer-neutral
//! [`command`] and [`model`] types from `bd-ui`.
#![deny(missing_docs)]

pub mod appearance;
pub mod components;
pub mod motion;
pub mod primitives;
pub mod runtime;
pub mod surfaces;

pub use appearance::*;
pub use components::*;
pub use primitives::*;
pub use runtime::*;
pub use surfaces::*;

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
        use crate::components::controls::progress_fraction;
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
