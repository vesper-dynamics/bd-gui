//! Desktop palettes, semantic colors, and diff/typography tokens for `bd-gui`.
use bd_theme::Role;
use gpui::{Hsla, Pixels, px, rgb};
use std::sync::atomic::{AtomicU8, Ordering};

static ACTIVE_THEME: AtomicU8 = AtomicU8::new(0);

/// Curated desktop color themes sharing `bd-theme::Role` semantics.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum DesktopTheme {
    /// Warm dark plum-charcoal palette (Synweft default).
    #[default]
    Vesper,
    /// Neutral deep graphite dark palette.
    Obsidian,
    /// Calm warm light palette for bright workspaces.
    Dawn,
}

/// Complete resolved color table for a [`DesktopTheme`].
#[derive(Debug, Clone, Copy)]
pub struct Palette {
    /// Deep recessed canvas behind framed panels.
    pub canvas: Hsla,
    /// Primary panel/sidebar surface.
    pub panel: Hsla,
    /// Elevated card, composer, and input surface.
    pub raised: Hsla,
    /// Pointer hover / pressed surface.
    pub hover: Hsla,
    /// Subtle 1px hairline border and divider color.
    pub border: Hsla,
    /// Secondary/muted label and gutter ink.
    pub muted: Hsla,
    /// Active selection / focus pill fill.
    pub focus: Hsla,
    /// Primary accent (headings, focus rings, active glyphs).
    pub accent: Hsla,
    /// Success / addition / literal ink.
    pub success: Hsla,
    /// Warning / modified / alert ink.
    pub alert: Hsla,
    /// Error / deletion / danger ink.
    pub error: Hsla,
    /// Primary body and code ink.
    pub body: Hsla,
    /// Subtle row background for added diff lines.
    pub diff_added_bg: Hsla,
    /// Subtle row background for removed diff lines.
    pub diff_removed_bg: Hsla,
    /// Subtle row background for in-place modified diff lines.
    pub diff_modified_bg: Hsla,
    /// Highlight background for inline inserted tokens.
    pub diff_added_inline: Hsla,
    /// Highlight background for inline removed tokens.
    pub diff_removed_inline: Hsla,
}

impl DesktopTheme {
    /// Stable chooser ordering; persist the string identifier rather than an enum index.
    pub const ALL: [Self; 3] = [Self::Vesper, Self::Obsidian, Self::Dawn];

    /// Stable identifier for a host's saved appearance settings.
    pub const fn id(self) -> &'static str {
        match self {
            Self::Vesper => "vesper",
            Self::Obsidian => "obsidian",
            Self::Dawn => "dawn",
        }
    }

    /// Resolve a saved identifier without silently accepting an unknown theme.
    pub fn from_id(id: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|theme| theme.id() == id)
    }

    /// Resolve this theme into concrete GPUI [`Hsla`] colors.
    pub fn palette(self) -> Palette {
        match self {
            Self::Vesper => Palette {
                canvas: rgb(0x131116).into(),
                panel: rgb(0x1a161c).into(),
                raised: rgb(0x252029).into(),
                hover: rgb(0x332b38).into(),
                border: rgb(0x3e3543).into(),
                muted: rgb(0xa398ab).into(),
                focus: rgb(0x4e394b).into(),
                accent: rgb(0xd2a8e8).into(),
                success: rgb(0x8adebf).into(),
                alert: rgb(0xffcb8f).into(),
                error: rgb(0xff98a4).into(),
                body: rgb(0xf2edf6).into(),
                diff_added_bg: rgb(0x162925).into(),
                diff_removed_bg: rgb(0x2d1a22).into(),
                diff_modified_bg: rgb(0x231d29).into(),
                diff_added_inline: rgb(0x1b3d35).into(),
                diff_removed_inline: rgb(0x4a2230).into(),
            },
            Self::Obsidian => Palette {
                canvas: rgb(0x111216).into(),
                panel: rgb(0x16171d).into(),
                raised: rgb(0x20222a).into(),
                hover: rgb(0x2d303c).into(),
                border: rgb(0x363946).into(),
                muted: rgb(0x9ca0b0).into(),
                focus: rgb(0x373c54).into(),
                accent: rgb(0xb4befe).into(),
                success: rgb(0xa6e3a1).into(),
                alert: rgb(0xf9e2af).into(),
                error: rgb(0xf38ba8).into(),
                body: rgb(0xedf0f8).into(),
                diff_added_bg: rgb(0x162820).into(),
                diff_removed_bg: rgb(0x2e1a22).into(),
                diff_modified_bg: rgb(0x202230).into(),
                diff_added_inline: rgb(0x1e4031).into(),
                diff_removed_inline: rgb(0x4c2130).into(),
            },
            Self::Dawn => Palette {
                canvas: rgb(0xf4f0ec).into(),
                panel: rgb(0xfaf7f4).into(),
                raised: rgb(0xffffff).into(),
                hover: rgb(0xede6df).into(),
                border: rgb(0xdcd3ca).into(),
                muted: rgb(0x6e6473).into(),
                focus: rgb(0xe7d9e8).into(),
                accent: rgb(0x7c3f99).into(),
                success: rgb(0x1f7a5a).into(),
                alert: rgb(0x95560f).into(),
                error: rgb(0xb8324a).into(),
                body: rgb(0x241e28).into(),
                diff_added_bg: rgb(0xe7f6ef).into(),
                diff_removed_bg: rgb(0xfbe8ec).into(),
                diff_modified_bg: rgb(0xf2ecf7).into(),
                diff_added_inline: rgb(0xc6ebd9).into(),
                diff_removed_inline: rgb(0xf5c8d2).into(),
            },
        }
    }

    /// Resolve a `bd-theme::Role` in this desktop theme.
    pub fn color(self, role: Role) -> Hsla {
        self.palette().role(role)
    }
}

impl Palette {
    /// Map a semantic `bd-theme::Role` to its resolved color in this palette.
    pub fn role(&self, role: Role) -> Hsla {
        use Role::*;
        match role {
            Panel => self.panel,
            Raised => self.raised,
            Hover | Pressed => self.hover,
            Border | Grid => self.border,
            Muted | Comment | Gutter | Disabled => self.muted,
            Focus | FocusMatch => self.focus,
            Accent | Active | Info | Caret | Keyword | Match | Series1 => self.accent,
            Literal | Success | Series2 => self.success,
            Alert | Changed | Series3 => self.alert,
            Diagnostic | Error | Series4 => self.error,
            Code | Body => self.body,
        }
    }
}

/// Consistent typography size scale for Baby Dragon desktop apps.
#[derive(Debug, Clone, Copy)]
pub struct TypeScale;

impl TypeScale {
    /// Compact badge and metadata text (`11px`).
    pub const XS: Pixels = px(11.);
    /// Secondary labels and captions (`12px`).
    pub const SM: Pixels = px(12.);
    /// Standard UI control and list text (`13px`).
    pub const BASE: Pixels = px(13.);
    /// Panel titles and body copy (`14px`).
    pub const MD: Pixels = px(14.);
    /// Prominent view headings (`18px`).
    pub const LG: Pixels = px(18.);
    /// Document and modal hero titles (`22px`).
    pub const XL: Pixels = px(22.);
}

/// Active desktop theme currently used by [`color`], [`canvas_bg`], and [`palette`].
pub fn active_theme() -> DesktopTheme {
    match ACTIVE_THEME.load(Ordering::Relaxed) {
        1 => DesktopTheme::Obsidian,
        2 => DesktopTheme::Dawn,
        _ => DesktopTheme::Vesper,
    }
}

/// Set the active desktop theme for subsequent GPUI renders.
pub fn set_theme(theme: DesktopTheme) {
    let code = match theme {
        DesktopTheme::Vesper => 0,
        DesktopTheme::Obsidian => 1,
        DesktopTheme::Dawn => 2,
    };
    ACTIVE_THEME.store(code, Ordering::Relaxed);
}

/// Resolved [`Palette`] for the currently active [`DesktopTheme`].
pub fn palette() -> Palette {
    active_theme().palette()
}

/// Resolve shared semantic roles for the currently active desktop theme.
pub fn color(role: Role) -> Hsla {
    active_theme().color(role)
}

/// Deep recessed canvas surface behind framed panels and cards.
pub fn canvas_bg() -> Hsla {
    palette().canvas
}

#[cfg(test)]
mod tests {
    use super::*;

    fn luminance(color: Hsla) -> f32 {
        let rgb = gpui::Rgba::from(color);
        let linear = |c: f32| {
            if c <= 0.04045 {
                c / 12.92
            } else {
                ((c + 0.055) / 1.055).powf(2.4)
            }
        };
        0.2126 * linear(rgb.r) + 0.7152 * linear(rgb.g) + 0.0722 * linear(rgb.b)
    }

    fn contrast(a: Hsla, b: Hsla) -> f32 {
        let a = luminance(a);
        let b = luminance(b);
        (a.max(b) + 0.05) / (a.min(b) + 0.05)
    }

    #[test]
    fn palette_text_pairs_have_at_least_four_point_five_contrast() {
        for theme in DesktopTheme::ALL {
            assert_eq!(DesktopTheme::from_id(theme.id()), Some(theme));
            let p = theme.palette();
            for fg in [p.body, p.muted, p.accent, p.success, p.alert, p.error] {
                for bg in [p.canvas, p.panel, p.raised] {
                    assert!(contrast(fg, bg) >= 4.5, "{theme:?}: {}", contrast(fg, bg));
                }
            }
            assert!(contrast(p.body, p.focus) >= 4.5);
            assert!(contrast(p.accent, p.focus) >= 4.5);
        }
        assert_eq!(DesktopTheme::from_id("unknown"), None);
    }
}
