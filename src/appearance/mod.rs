//! Semantic styling and inherited `bd-theme` appearance.

pub mod sync;
pub mod theme;

pub use bd_theme::{Role, settings::FontScale};
pub use sync::{
    choose_shared_font_scale, choose_shared_theme, product_default_theme, start_theme_sync,
    start_theme_sync_with_preview, theme_sync_error,
};
pub use theme::{
    Density, DesktopTheme, Palette, Shape, TypeScale, active_density, active_font_scale,
    active_theme, canvas_bg, color, palette, scale_font, set_density, set_theme,
};
