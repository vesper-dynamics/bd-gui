//! Corner radii, semantic borders, and dark/light-aware elevation depth.

use super::theme::{DesktopTheme, active_theme};
use gpui::{BoxShadow, Hsla, Pixels, Rgba, Styled, point, px};

/// Shared Material-inspired corner radius scale for outer surfaces and controls.
pub struct Shape;

impl Shape {
    /// Extra-small corner radius (`4px`) for keycaps and tight inline indicators.
    pub fn xs() -> Pixels {
        px(4.)
    }

    /// Small corner radius (`8px`) for compact rows and nested chips.
    pub fn sm() -> Pixels {
        px(8.)
    }

    /// Medium corner radius (`12px`) for buttons, inputs, and segmented controls.
    pub fn md() -> Pixels {
        px(12.)
    }

    /// Large corner radius (`16px`) for cards, menus, and popovers.
    pub fn lg() -> Pixels {
        px(16.)
    }

    /// Extra-large corner radius (`24px`) for primary floating panels and sheets.
    pub fn xl() -> Pixels {
        px(24.)
    }

    /// Full pill radius (`9999px`) for switches, badges, and floating islands.
    pub fn full() -> Pixels {
        px(9999.)
    }
}

/// Semantic border prominence; prefer whitespace and tonal contrast before adding outlines.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BorderRole {
    /// Transparent / no visible outline.
    None,
    /// Low-contrast `1px` separator between adjacent regions.
    Hairline,
    /// Restrained `1px` edge for raised inputs, menus, and overlays.
    Subtle,
    /// Emphasized `1px` edge for active or selected controls.
    Emphasis,
    /// Unmistakable `2px` keyboard focus ring.
    Focus,
}

/// Resolved border color and stroke width.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct BorderStyle {
    /// Border stroke color.
    pub color: Hsla,
    /// Border stroke width in logical pixels.
    pub width: Pixels,
}

/// Resolve [`BorderStyle`] for `role` in a specific [`DesktopTheme`].
pub fn border_style_for(theme: DesktopTheme, role: BorderRole) -> BorderStyle {
    let p = theme.palette();
    let light = theme.is_light();
    match role {
        BorderRole::None => BorderStyle {
            color: p.border.opacity(0.0),
            width: px(0.),
        },
        BorderRole::Hairline => BorderStyle {
            color: p.border.opacity(if light { 0.55 } else { 0.34 }),
            width: px(1.),
        },
        BorderRole::Subtle => BorderStyle {
            color: p.border.opacity(if light { 0.85 } else { 0.60 }),
            width: px(1.),
        },
        BorderRole::Emphasis => BorderStyle {
            color: p.accent.opacity(if light { 0.55 } else { 0.48 }),
            width: px(1.),
        },
        BorderRole::Focus => BorderStyle {
            color: p.accent,
            width: px(2.),
        },
    }
}

/// Resolve [`BorderStyle`] for `role` in the currently active theme.
pub fn border_style(role: BorderRole) -> BorderStyle {
    border_style_for(active_theme(), role)
}

/// Restrained elevation levels reserved for surfaces actually above the work.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Elevation {
    /// Flush with its parent surface; no drop shadow.
    Flat,
    /// Slight lift for raised controls and active segments.
    Subtle,
    /// Floating toolbars, popovers, and activity islands.
    Floating,
    /// Topmost modal sheets and menus over a dimmed scrim.
    Overlay,
}

impl Elevation {
    /// All elevation levels from flush to topmost overlay.
    pub const ALL: [Self; 4] = [Self::Flat, Self::Subtle, Self::Floating, Self::Overlay];

    /// Human-readable label for reference catalogues.
    pub const fn label(self) -> &'static str {
        match self {
            Self::Flat => "Flat",
            Self::Subtle => "Subtle",
            Self::Floating => "Floating",
            Self::Overlay => "Overlay",
        }
    }
}

/// Resolved shadow and optional scrim for an [`Elevation`] tier.
#[derive(Debug, Clone)]
pub struct ElevationStyle {
    /// Drop shadows applied to the elevated surface.
    pub shadows: Vec<BoxShadow>,
    /// Optional modal scrim behind an overlay surface.
    pub scrim: Option<Hsla>,
}

/// Resolve [`ElevationStyle`] for `elevation` in a specific [`DesktopTheme`].
pub fn elevation_style_for(theme: DesktopTheme, elevation: Elevation) -> ElevationStyle {
    let p = theme.palette();
    let light = theme.is_light();
    let shadow_color = |alpha: f32| -> Hsla {
        Rgba {
            r: 0.,
            g: 0.,
            b: 0.,
            a: alpha,
        }
        .into()
    };
    match elevation {
        Elevation::Flat => ElevationStyle {
            shadows: Vec::new(),
            scrim: None,
        },
        Elevation::Subtle => ElevationStyle {
            shadows: vec![BoxShadow {
                color: shadow_color(if light { 0.08 } else { 0.24 }),
                offset: point(px(0.), px(1.)),
                blur_radius: px(3.),
                spread_radius: px(0.),
                inset: false,
            }],
            scrim: None,
        },
        Elevation::Floating => ElevationStyle {
            shadows: vec![
                BoxShadow {
                    color: shadow_color(if light { 0.12 } else { 0.36 }),
                    offset: point(px(0.), px(6.)),
                    blur_radius: px(16.),
                    spread_radius: px(-2.),
                    inset: false,
                },
                BoxShadow {
                    color: shadow_color(if light { 0.06 } else { 0.20 }),
                    offset: point(px(0.), px(2.)),
                    blur_radius: px(4.),
                    spread_radius: px(0.),
                    inset: false,
                },
            ],
            scrim: None,
        },
        Elevation::Overlay => ElevationStyle {
            shadows: vec![
                BoxShadow {
                    color: shadow_color(if light { 0.18 } else { 0.48 }),
                    offset: point(px(0.), px(12.)),
                    blur_radius: px(28.),
                    spread_radius: px(-4.),
                    inset: false,
                },
                BoxShadow {
                    color: shadow_color(if light { 0.08 } else { 0.24 }),
                    offset: point(px(0.), px(3.)),
                    blur_radius: px(8.),
                    spread_radius: px(0.),
                    inset: false,
                },
            ],
            scrim: Some(p.scrim),
        },
    }
}

/// Resolve [`ElevationStyle`] for `elevation` in the currently active theme.
pub fn elevation_style(elevation: Elevation) -> ElevationStyle {
    elevation_style_for(active_theme(), elevation)
}

/// Apply an [`Elevation`] shadow treatment to any [`Styled`] element.
pub fn apply_elevation<E: Styled>(element: E, elevation: Elevation) -> E {
    let style = elevation_style(elevation);
    if style.shadows.is_empty() {
        element
    } else {
        element.shadow(style.shadows)
    }
}
