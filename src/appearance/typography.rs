//! Typography hierarchy, scale tokens, and live font scaling.

use super::theme::{color, scale_font};
use bd_theme::Role;
use gpui::{Div, FontWeight, Pixels, Styled, px};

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

    /// Scaled badge/metadata text. Legacy constants above remain unscaled.
    pub fn xs() -> Pixels {
        scale_font(Self::XS)
    }
    /// Scaled secondary text.
    pub fn sm() -> Pixels {
        scale_font(Self::SM)
    }
    /// Scaled standard UI text.
    pub fn base() -> Pixels {
        scale_font(Self::BASE)
    }
    /// Scaled body/panel text.
    pub fn md() -> Pixels {
        scale_font(Self::MD)
    }
    /// Scaled prominent heading.
    pub fn lg() -> Pixels {
        scale_font(Self::LG)
    }
    /// Scaled document/modal hero title.
    pub fn xl() -> Pixels {
        scale_font(Self::XL)
    }
}

/// Semantic text hierarchy roles pairing scaled size, line height, weight, and ink.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TextRole {
    /// Hero or modal headline (`22px / 30px`, semibold).
    Hero,
    /// View or panel title (`18px / 25px`, semibold).
    Title,
    /// Section heading (`14px / 21px`, semibold).
    Heading,
    /// Primary readable prose and document copy (`14px / 21px`, normal).
    Body,
    /// Control labels, menu items, and list rows (`13px / 19px`, medium).
    Label,
    /// Supporting metadata, timestamps, and hints (`12px / 17px`, normal, muted ink).
    Meta,
    /// Monospaced code, paths, and identifiers (`13px / 19px`, normal).
    Code,
}

impl TextRole {
    /// All semantic text roles in descending visual prominence.
    pub const ALL: [Self; 7] = [
        Self::Hero,
        Self::Title,
        Self::Heading,
        Self::Body,
        Self::Label,
        Self::Meta,
        Self::Code,
    ];

    /// Human-readable label for reference catalogues.
    pub const fn label(self) -> &'static str {
        match self {
            Self::Hero => "Hero",
            Self::Title => "Title",
            Self::Heading => "Heading",
            Self::Body => "Body",
            Self::Label => "Label",
            Self::Meta => "Meta",
            Self::Code => "Code",
        }
    }
}

/// Resolved typography specification at the currently active UI font scale.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct TextStyle {
    /// Scaled font size in logical pixels.
    pub size: Pixels,
    /// Scaled line height in logical pixels.
    pub line_height: Pixels,
    /// Font weight for this text tier.
    pub weight: FontWeight,
    /// Default semantic ink role.
    pub ink: Role,
    /// Whether this role prefers a monospaced typeface.
    pub monospace: bool,
}

/// Resolve [`TextStyle`] for `role` at the currently active font scale.
pub fn text_style(role: TextRole) -> TextStyle {
    match role {
        TextRole::Hero => TextStyle {
            size: TypeScale::xl(),
            line_height: scale_font(px(30.)),
            weight: FontWeight::SEMIBOLD,
            ink: Role::Body,
            monospace: false,
        },
        TextRole::Title => TextStyle {
            size: TypeScale::lg(),
            line_height: scale_font(px(25.)),
            weight: FontWeight::SEMIBOLD,
            ink: Role::Body,
            monospace: false,
        },
        TextRole::Heading => TextStyle {
            size: TypeScale::md(),
            line_height: scale_font(px(21.)),
            weight: FontWeight::SEMIBOLD,
            ink: Role::Body,
            monospace: false,
        },
        TextRole::Body => TextStyle {
            size: TypeScale::md(),
            line_height: scale_font(px(21.)),
            weight: FontWeight::NORMAL,
            ink: Role::Body,
            monospace: false,
        },
        TextRole::Label => TextStyle {
            size: TypeScale::base(),
            line_height: scale_font(px(19.)),
            weight: FontWeight::MEDIUM,
            ink: Role::Body,
            monospace: false,
        },
        TextRole::Meta => TextStyle {
            size: TypeScale::sm(),
            line_height: scale_font(px(17.)),
            weight: FontWeight::NORMAL,
            ink: Role::Muted,
            monospace: false,
        },
        TextRole::Code => TextStyle {
            size: TypeScale::base(),
            line_height: scale_font(px(19.)),
            weight: FontWeight::NORMAL,
            ink: Role::Code,
            monospace: true,
        },
    }
}

/// Apply a semantic [`TextRole`] (scaled size, line height, weight, and ink) to a `Div`.
pub fn apply_text(div: Div, role: TextRole) -> Div {
    let style = text_style(role);
    let mut styled = div
        .text_size(style.size)
        .line_height(style.line_height)
        .font_weight(style.weight)
        .text_color(color(style.ink));
    if style.monospace {
        styled = styled.font_family("monospace");
    }
    styled
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn text_hierarchy_sizes_and_line_heights_are_well_ordered() {
        let hero = text_style(TextRole::Hero);
        let title = text_style(TextRole::Title);
        let body = text_style(TextRole::Body);
        let label = text_style(TextRole::Label);
        let meta = text_style(TextRole::Meta);
        assert!(hero.size > title.size);
        assert!(title.size > body.size);
        assert!(body.size >= label.size);
        assert!(label.size > meta.size);
        for role in TextRole::ALL {
            let style = text_style(role);
            assert!(style.line_height > style.size);
        }
    }
}
