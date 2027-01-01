//! Desktop palettes, semantic colors, and WCAG contrast verification for `bd-gui`.
use bd_theme::{Ink, Role, Theme, settings::FontScale};
use gpui::{Hsla, Pixels, Rgba, rgb};
use std::sync::atomic::{AtomicU8, AtomicU16, Ordering};

pub use super::layout::{Density, active_density, set_density};
pub use super::shape::Shape;
pub use super::typography::TypeScale;

static ACTIVE_THEME: AtomicU8 = AtomicU8::new(0);
static ACTIVE_FONT_SCALE: AtomicU16 = AtomicU16::new(100);

/// Current process-local UI font scale; shared sync updates it on confirmed writes.
pub fn active_font_scale() -> FontScale {
    FontScale::new(ACTIVE_FONT_SCALE.load(Ordering::Relaxed)).unwrap_or_default()
}
pub(crate) fn set_font_scale(scale: FontScale) {
    ACTIVE_FONT_SCALE.store(scale.percent(), Ordering::Relaxed);
}
/// Apply the current UI font scale to an explicit typography/line-height size.
/// This deliberately does not alter arbitrary layout dimensions or icons.
pub fn scale_font(px: Pixels) -> Pixels {
    px * active_font_scale().factor()
}

/// Curated desktop color themes sharing `bd-theme::Role` semantics.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum DesktopTheme {
    /// Baby Dragon black surfaces with a blood-red accent.
    #[default]
    Dragon,
    /// Neutral Material-inspired dark palette.
    Dark,
    /// Neutral Material-inspired light palette for bright workspaces.
    Light,
    /// Warm dark plum-charcoal palette (Vesper personal identity).
    Vesper,
    /// Neutral deep graphite dark palette.
    Obsidian,
    /// Calm warm light palette for bright workspaces.
    Dawn,
    /// Mint and sea green.
    Aurora,
    /// Warm copper and orange.
    Ember,
    /// Green phosphor on black.
    Matrix,
    /// Cyan on deep blue.
    Ocean,
    /// Woodland green.
    Forest,
    /// Rose and plum.
    Rose,
    /// Warm amber.
    Solar,
    /// Frosted light blue.
    Arctic,
    /// Deep indigo.
    Midnight,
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
    /// Floating popover, menu, and dialog surface.
    pub overlay: Hsla,
    /// Translucent scrim behind modal overlays.
    pub scrim: Hsla,
    /// Pointer hover surface.
    pub hover: Hsla,
    /// Active pointer press surface (distinct from hover).
    pub pressed: Hsla,
    /// Subtle 1px hairline border and divider color.
    pub border: Hsla,
    /// Secondary/muted label and gutter ink.
    pub muted: Hsla,
    /// Reduced-emphasis ink for unavailable controls.
    pub disabled: Hsla,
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
    pub const ALL: [Self; 15] = [
        Self::Dragon,
        Self::Dark,
        Self::Light,
        Self::Vesper,
        Self::Obsidian,
        Self::Dawn,
        Self::Aurora,
        Self::Ember,
        Self::Matrix,
        Self::Ocean,
        Self::Forest,
        Self::Rose,
        Self::Solar,
        Self::Arctic,
        Self::Midnight,
    ];

    /// Stable identifier for a host's saved appearance settings.
    pub const fn id(self) -> &'static str {
        match self {
            Self::Dragon => "dragon",
            Self::Dark => "dark",
            Self::Light => "light",
            Self::Vesper => "vesper",
            Self::Obsidian => "obsidian",
            Self::Dawn => "dawn",
            Self::Aurora => "aurora",
            Self::Ember => "ember",
            Self::Matrix => "matrix",
            Self::Ocean => "ocean",
            Self::Forest => "forest",
            Self::Rose => "rose",
            Self::Solar => "solar",
            Self::Arctic => "arctic",
            Self::Midnight => "midnight",
        }
    }

    /// Human-readable label for theme pickers.
    pub const fn label(self) -> &'static str {
        match self {
            Self::Dragon => "Dragon",
            Self::Dark => "Dark",
            Self::Light => "Light",
            Self::Vesper => "Vesper",
            Self::Obsidian => "Obsidian",
            Self::Dawn => "Dawn",
            Self::Aurora => "Aurora",
            Self::Ember => "Ember",
            Self::Matrix => "Matrix",
            Self::Ocean => "Ocean",
            Self::Forest => "Forest",
            Self::Rose => "Rose",
            Self::Solar => "Solar",
            Self::Arctic => "Arctic",
            Self::Midnight => "Midnight",
        }
    }

    /// Whether this theme uses a light background polarity.
    pub const fn is_light(self) -> bool {
        matches!(self, Self::Light | Self::Dawn | Self::Arctic)
    }

    /// Cycle in chooser order without mutating saved preferences.
    pub fn next(self) -> Self {
        Self::ALL[(self as usize + 1) % Self::ALL.len()]
    }

    /// Resolve a saved identifier without silently accepting an unknown theme.
    pub fn from_id(id: &str) -> Option<Self> {
        Self::ALL
            .into_iter()
            .find(|theme| theme.id() == id || theme.label() == id)
    }

    /// Resolve this theme into concrete GPUI [`Hsla`] colors.
    pub fn palette(self) -> Palette {
        match self {
            Self::Dragon => Palette {
                canvas: rgb(0x090708).into(),
                panel: rgb(0x130c0e).into(),
                raised: rgb(0x1e1014).into(),
                overlay: rgb(0x251318).into(),
                scrim: Rgba {
                    r: 0.02,
                    g: 0.01,
                    b: 0.01,
                    a: 0.62,
                }
                .into(),
                hover: rgb(0x30171c).into(),
                pressed: rgb(0x3b1b22).into(),
                border: rgb(0x49252b).into(),
                muted: rgb(0xbca6a9).into(),
                disabled: rgb(0x7c686b).into(),
                focus: rgb(0x3e131b).into(),
                accent: rgb(0xec737d).into(),
                success: rgb(0x8bd9ae).into(),
                alert: rgb(0xeab873).into(),
                error: rgb(0xff9f9f).into(),
                body: rgb(0xf5e9e9).into(),
                diff_added_bg: rgb(0x10241b).into(),
                diff_removed_bg: rgb(0x301417).into(),
                diff_modified_bg: rgb(0x261b14).into(),
                diff_added_inline: rgb(0x193a28).into(),
                diff_removed_inline: rgb(0x4f1d24).into(),
            },
            Self::Dark => Palette {
                canvas: rgb(0x111318).into(),
                panel: rgb(0x191c22).into(),
                raised: rgb(0x232730).into(),
                overlay: rgb(0x2a2f3a).into(),
                scrim: Rgba {
                    r: 0.03,
                    g: 0.04,
                    b: 0.06,
                    a: 0.58,
                }
                .into(),
                hover: rgb(0x2d323d).into(),
                pressed: rgb(0x363d4a).into(),
                border: rgb(0x3a404d).into(),
                muted: rgb(0x9ea5b4).into(),
                disabled: rgb(0x6d7483).into(),
                focus: rgb(0x243b5c).into(),
                accent: rgb(0xa8c7fa).into(),
                success: rgb(0x81c995).into(),
                alert: rgb(0xfdd663).into(),
                error: rgb(0xf28b82).into(),
                body: rgb(0xe8ecf3).into(),
                diff_added_bg: rgb(0x15291e).into(),
                diff_removed_bg: rgb(0x2e191a).into(),
                diff_modified_bg: rgb(0x1b2434).into(),
                diff_added_inline: rgb(0x1e402c).into(),
                diff_removed_inline: rgb(0x4b2224).into(),
            },
            Self::Light => Palette {
                canvas: rgb(0xf1f3f7).into(),
                panel: rgb(0xf8f9fc).into(),
                raised: rgb(0xffffff).into(),
                overlay: rgb(0xffffff).into(),
                scrim: Rgba {
                    r: 0.08,
                    g: 0.10,
                    b: 0.15,
                    a: 0.28,
                }
                .into(),
                hover: rgb(0xe6eaf2).into(),
                pressed: rgb(0xd9e0ec).into(),
                border: rgb(0xd0d6e2).into(),
                muted: rgb(0x5a6270).into(),
                disabled: rgb(0x858d9b).into(),
                focus: rgb(0xd6e4fa).into(),
                accent: rgb(0x1a56b0).into(),
                success: rgb(0x186a3b).into(),
                alert: rgb(0x8a5200).into(),
                error: rgb(0xb3261e).into(),
                body: rgb(0x1b1f26).into(),
                diff_added_bg: rgb(0xe6f4ea).into(),
                diff_removed_bg: rgb(0xfce8e6).into(),
                diff_modified_bg: rgb(0xe8f0fe).into(),
                diff_added_inline: rgb(0xcdebd6).into(),
                diff_removed_inline: rgb(0xf6cbc7).into(),
            },
            Self::Vesper => Palette {
                canvas: rgb(0x131116).into(),
                panel: rgb(0x1a161c).into(),
                raised: rgb(0x252029).into(),
                overlay: rgb(0x2d2732).into(),
                scrim: Rgba {
                    r: 0.04,
                    g: 0.03,
                    b: 0.05,
                    a: 0.60,
                }
                .into(),
                hover: rgb(0x332b38).into(),
                pressed: rgb(0x3e3445).into(),
                border: rgb(0x3e3543).into(),
                muted: rgb(0xa398ab).into(),
                disabled: rgb(0x73697a).into(),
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
                overlay: rgb(0x272a34).into(),
                scrim: Rgba {
                    r: 0.03,
                    g: 0.03,
                    b: 0.05,
                    a: 0.60,
                }
                .into(),
                hover: rgb(0x2d303c).into(),
                pressed: rgb(0x373b49).into(),
                border: rgb(0x363946).into(),
                muted: rgb(0x9ca0b0).into(),
                disabled: rgb(0x6c7080).into(),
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
                overlay: rgb(0xffffff).into(),
                scrim: Rgba {
                    r: 0.12,
                    g: 0.09,
                    b: 0.14,
                    a: 0.28,
                }
                .into(),
                hover: rgb(0xede6df).into(),
                pressed: rgb(0xe2d8ce).into(),
                border: rgb(0xdcd3ca).into(),
                muted: rgb(0x6e6473).into(),
                disabled: rgb(0x938998).into(),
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
            other => shared_palette(match other {
                Self::Aurora => Theme::Aurora,
                Self::Ember => Theme::Ember,
                Self::Matrix => Theme::Matrix,
                Self::Ocean => Theme::Ocean,
                Self::Forest => Theme::Forest,
                Self::Rose => Theme::Rose,
                Self::Solar => Theme::Solar,
                Self::Arctic => Theme::Arctic,
                Self::Midnight => Theme::Midnight,
                _ => Theme::Vesper,
            }),
        }
    }

    /// Resolve a `bd-theme::Role` in this desktop theme.
    pub fn color(self, role: Role) -> Hsla {
        self.palette().role(role)
    }
}

// New desktop choices draw their semantic inks from the common theme crate.
// RGB interpolation gives the desktop softly tinted surfaces and diff fills,
// without assuming that a terminal's palette slots are physically remapped.
fn shared_palette(theme: Theme) -> Palette {
    let resolve = |ink: Option<u8>| {
        let [r, g, b] = ink.and_then(|i| Ink::Index(i).rgb()).unwrap_or_default();
        rgb((u32::from(r) << 16) | (u32::from(g) << 8) | u32::from(b)).into()
    };
    let fg = |role| resolve(theme.paint(role).fg);
    let bg = |role| resolve(theme.paint(role).bg);
    let canvas = bg(Role::Body);
    let body = fg(Role::Body);
    let accent = fg(Role::Accent);
    let muted = fg(Role::Muted);
    let success = fg(Role::Success);
    let alert = fg(Role::Alert);
    let error = fg(Role::Error);
    let light = relative_luminance(canvas) > 0.5;
    Palette {
        canvas,
        panel: tint(canvas, accent, 0.035),
        raised: tint(canvas, accent, 0.065),
        overlay: tint(canvas, accent, if light { 0.04 } else { 0.095 }),
        scrim: Rgba {
            r: 0.04,
            g: 0.05,
            b: 0.08,
            a: if light { 0.28 } else { 0.60 },
        }
        .into(),
        hover: tint(canvas, accent, 0.10),
        pressed: tint(canvas, accent, 0.15),
        border: tint(canvas, accent, 0.20),
        muted,
        disabled: tint(muted, canvas, 0.35),
        focus: tint(canvas, accent, 0.14),
        accent,
        success,
        alert,
        error,
        body,
        diff_added_bg: tint(canvas, success, 0.10),
        diff_removed_bg: tint(canvas, error, 0.10),
        diff_modified_bg: tint(canvas, alert, 0.08),
        diff_added_inline: tint(canvas, success, 0.18),
        diff_removed_inline: tint(canvas, error, 0.18),
    }
}

fn tint(base: Hsla, accent: Hsla, amount: f32) -> Hsla {
    let a = Rgba::from(base);
    let b = Rgba::from(accent);
    let mix = |x, y| x + (y - x) * amount;
    Rgba {
        r: mix(a.r, b.r),
        g: mix(a.g, b.g),
        b: mix(a.b, b.b),
        a: 1.0,
    }
    .into()
}

pub(crate) fn relative_luminance(color: Hsla) -> f32 {
    let rgb = Rgba::from(color);
    let linear = |c: f32| {
        if c <= 0.04045 {
            c / 12.92
        } else {
            ((c + 0.055) / 1.055).powf(2.4)
        }
    };
    0.2126 * linear(rgb.r) + 0.7152 * linear(rgb.g) + 0.0722 * linear(rgb.b)
}

/// WCAG 2.2 relative contrast ratio between two opaque colors (`1.0..=21.0`).
pub fn contrast_ratio(a: Hsla, b: Hsla) -> f32 {
    let a = relative_luminance(a);
    let b = relative_luminance(b);
    (a.max(b) + 0.05) / (a.min(b) + 0.05)
}

impl Palette {
    /// Map a semantic `bd-theme::Role` to its resolved color in this palette.
    pub fn role(&self, role: Role) -> Hsla {
        use Role::*;
        match role {
            Panel => self.panel,
            Raised => self.raised,
            Hover => self.hover,
            Pressed => self.pressed,
            Border | Grid => self.border,
            Muted | Comment | Gutter => self.muted,
            Disabled => self.disabled,
            Focus | FocusMatch => self.focus,
            Accent | Active | Info | Caret | Keyword | Match | Series1 => self.accent,
            Literal | Success | Series2 => self.success,
            Alert | Changed | Series3 => self.alert,
            Diagnostic | Error | Series4 => self.error,
            Code | Body => self.body,
        }
    }
}

/// Active desktop theme currently used by [`color`], [`canvas_bg`], and [`palette`].
pub fn active_theme() -> DesktopTheme {
    DesktopTheme::ALL
        .get(usize::from(ACTIVE_THEME.load(Ordering::Relaxed)))
        .copied()
        .unwrap_or_default()
}

/// Set the active desktop theme for subsequent GPUI renders.
pub fn set_theme(theme: DesktopTheme) {
    let code = theme as u8;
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

    #[test]
    fn palette_text_pairs_have_at_least_four_point_five_contrast() {
        for theme in DesktopTheme::ALL {
            assert_eq!(DesktopTheme::from_id(theme.id()), Some(theme));
            assert_eq!(DesktopTheme::from_id(theme.label()), Some(theme));
            let p = theme.palette();
            assert_eq!(
                theme.is_light(),
                relative_luminance(p.canvas) > 0.5,
                "{theme:?} polarity mismatch"
            );
            assert_ne!(
                p.hover, p.pressed,
                "{theme:?} hover and pressed must differ"
            );
            for fg in [p.body, p.muted, p.accent, p.success, p.alert, p.error] {
                for bg in [p.canvas, p.panel, p.raised, p.overlay] {
                    assert!(
                        contrast_ratio(fg, bg) >= 4.5,
                        "{theme:?}: {}",
                        contrast_ratio(fg, bg)
                    );
                }
            }
            assert!(
                contrast_ratio(p.body, p.focus) >= 4.5,
                "{theme:?} body/focus"
            );
            assert!(
                contrast_ratio(p.accent, p.focus) >= 4.5,
                "{theme:?} accent/focus"
            );
            assert!(
                contrast_ratio(p.body, p.hover) >= 4.5,
                "{theme:?} body/hover"
            );
            assert!(
                contrast_ratio(p.body, p.pressed) >= 4.5,
                "{theme:?} body/pressed"
            );
        }
        assert_eq!(DesktopTheme::from_id("unknown"), None);
        let mut theme = DesktopTheme::default();
        for expected in DesktopTheme::ALL {
            assert_eq!(theme, expected);
            theme = theme.next();
        }
        assert_eq!(theme, DesktopTheme::default());
    }
}
