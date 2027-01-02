//! Semantic styling, typography, spacing, shape, elevation, states, and inherited `bd-theme` appearance.

pub(crate) mod layout;
pub(crate) mod shape;
pub(crate) mod states;
pub(crate) mod surfaces;
pub(crate) mod sync;
pub(crate) mod theme;
pub(crate) mod typography;

pub use bd_theme::{Role, settings::FontScale};
pub use layout::{Density, Space, active_density, set_density};
pub use shape::{
    BorderRole, BorderStyle, Elevation, ElevationStyle, Shape, apply_elevation, border_style,
    border_style_for, elevation_style, elevation_style_for,
};
pub use states::{
    ButtonVariant, ControlState, InteractionState, StateStyle, apply_state, control_state_style,
    control_state_style_for,
};
pub use surfaces::{SurfaceRole, SurfaceTokens, apply_surface, surface_tokens, surface_tokens_for};
pub use sync::{
    ThemeError, choose_next_shared_theme, choose_shared_font_scale, choose_shared_theme,
    product_default_theme, start_theme_sync, start_theme_sync_with_preview,
    start_theme_sync_with_store, theme_sync_error,
};
pub use theme::{
    DesktopTheme, Palette, active_font_scale, active_theme, canvas_bg, color, contrast_ratio,
    palette, scale_font, set_theme,
};
pub use typography::{TextRole, TextStyle, TypeScale, apply_text, text_style};
