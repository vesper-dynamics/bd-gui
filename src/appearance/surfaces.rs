//! Semantic surface hierarchy: canvas, content, raised, selected, and overlay.
//!
//! Hierarchy is established primarily through tonal contrast, spacing, and shape
//! rather than stacked decorative borders.

use super::{
    shape::{BorderRole, Elevation, apply_elevation, border_style_for},
    theme::{DesktopTheme, active_theme},
};
use gpui::{Hsla, Styled};

/// Meaningful visual surface tiers across Baby Dragon applications.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SurfaceRole {
    /// Deep recessed window/backdrop canvas behind primary work.
    Canvas,
    /// Primary content sheet or sidebar region.
    Content,
    /// Contextual control group, input, or card lifted above content.
    Raised,
    /// Persistently selected or active item surface.
    Selected,
    /// Floating menu, popover, island, or modal dialog above the work.
    Overlay,
}

impl SurfaceRole {
    /// Ordered surface tiers from deepest background to floating overlay.
    pub const ALL: [Self; 5] = [
        Self::Canvas,
        Self::Content,
        Self::Raised,
        Self::Selected,
        Self::Overlay,
    ];

    /// Human-readable name for reference catalogues and diagnostics.
    pub const fn label(self) -> &'static str {
        match self {
            Self::Canvas => "Canvas",
            Self::Content => "Content",
            Self::Raised => "Raised",
            Self::Selected => "Selected",
            Self::Overlay => "Overlay",
        }
    }
}

/// Resolved visual tokens for one [`SurfaceRole`].
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct SurfaceTokens {
    /// Surface fill color.
    pub bg: Hsla,
    /// Primary readable foreground ink on this surface.
    pub fg: Hsla,
    /// Secondary/supporting foreground ink on this surface.
    pub muted_fg: Hsla,
    /// Optional restrained border color when separation from the layer below is needed.
    pub border: Option<Hsla>,
    /// Depth treatment appropriate to this surface tier.
    pub elevation: Elevation,
}

/// Resolve [`SurfaceTokens`] for `role` in a specific [`DesktopTheme`].
pub fn surface_tokens_for(theme: DesktopTheme, role: SurfaceRole) -> SurfaceTokens {
    let p = theme.palette();
    match role {
        SurfaceRole::Canvas => SurfaceTokens {
            bg: p.canvas,
            fg: p.body,
            muted_fg: p.muted,
            border: None,
            elevation: Elevation::Flat,
        },
        SurfaceRole::Content => SurfaceTokens {
            bg: p.panel,
            fg: p.body,
            muted_fg: p.muted,
            border: None,
            elevation: Elevation::Flat,
        },
        SurfaceRole::Raised => SurfaceTokens {
            bg: p.raised,
            fg: p.body,
            muted_fg: p.muted,
            border: Some(border_style_for(theme, BorderRole::Hairline).color),
            elevation: Elevation::Subtle,
        },
        SurfaceRole::Selected => SurfaceTokens {
            bg: p.focus,
            fg: p.body,
            muted_fg: p.accent,
            border: Some(border_style_for(theme, BorderRole::Emphasis).color),
            elevation: Elevation::Flat,
        },
        SurfaceRole::Overlay => SurfaceTokens {
            bg: p.overlay,
            fg: p.body,
            muted_fg: p.muted,
            border: Some(border_style_for(theme, BorderRole::Subtle).color),
            elevation: Elevation::Overlay,
        },
    }
}

/// Resolve [`SurfaceTokens`] for `role` in the currently active theme.
pub fn surface_tokens(role: SurfaceRole) -> SurfaceTokens {
    surface_tokens_for(active_theme(), role)
}

/// Apply semantic surface fill, text ink, optional hairline border, and elevation to any [`Styled`] element.
pub fn apply_surface<E: Styled>(element: E, role: SurfaceRole) -> E {
    let tokens = surface_tokens(role);
    let mut styled = element.bg(tokens.bg).text_color(tokens.fg);
    if let Some(border) = tokens.border {
        styled = styled.border_1().border_color(border);
    }
    apply_elevation(styled, tokens.elevation)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::appearance::theme::contrast_ratio;

    #[test]
    fn all_surface_roles_meet_wcag_aa_text_contrast_across_themes() {
        for theme in DesktopTheme::ALL {
            for role in SurfaceRole::ALL {
                let t = surface_tokens_for(theme, role);
                assert!(
                    contrast_ratio(t.fg, t.bg) >= 4.5,
                    "{theme:?} {role:?} fg contrast {}",
                    contrast_ratio(t.fg, t.bg)
                );
                assert!(
                    contrast_ratio(t.muted_fg, t.bg) >= 4.5,
                    "{theme:?} {role:?} muted contrast {}",
                    contrast_ratio(t.muted_fg, t.bg)
                );
            }
        }
    }
}
