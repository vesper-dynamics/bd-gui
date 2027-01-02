//! Consistent resting, hover, pressed, selected, focused, and disabled control states.
//!
//! Hover is transient tonal emphasis; selection is persistent; keyboard focus is an
//! unmistakable outline that coexists with selection and hover.

use super::{
    shape::{BorderRole, border_style_for},
    theme::{DesktopTheme, active_theme},
};
use gpui::{Div, Hsla, Pixels, Styled, px};

/// Semantic visual prominence for interactive controls.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ButtonVariant {
    /// Emphasized primary action (accent/focus treatment).
    Primary,
    /// Subtle raised surface control.
    Secondary,
    /// Unframed ghost action that lifts on hover.
    Ghost,
    /// Destructive action tinted with error semantics.
    Danger,
}

impl ButtonVariant {
    /// All standard control tones in reference order.
    pub const ALL: [Self; 4] = [Self::Primary, Self::Secondary, Self::Ghost, Self::Danger];

    /// Human-readable label for reference catalogues.
    pub const fn label(self) -> &'static str {
        match self {
            Self::Primary => "Primary",
            Self::Secondary => "Secondary",
            Self::Ghost => "Ghost",
            Self::Danger => "Danger",
        }
    }
}

/// Base interactive state of a control.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum ControlState {
    /// Idle resting state.
    #[default]
    Resting,
    /// Transient pointer hover emphasis.
    Hover,
    /// Active pointer/key press.
    Pressed,
    /// Persistent active or selected state.
    Selected,
    /// Non-interactive unavailable state.
    Disabled,
}

/// Combined base state and keyboard-focus state so focus coexists with selection.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct InteractionState {
    /// Primary interaction state.
    pub base: ControlState,
    /// Whether this control currently holds visible keyboard focus.
    pub focused: bool,
}

impl InteractionState {
    /// Idle resting control without keyboard focus.
    pub const fn resting() -> Self {
        Self {
            base: ControlState::Resting,
            focused: false,
        }
    }

    /// Transient hover state.
    pub const fn hover() -> Self {
        Self {
            base: ControlState::Hover,
            focused: false,
        }
    }

    /// Active press state.
    pub const fn pressed() -> Self {
        Self {
            base: ControlState::Pressed,
            focused: false,
        }
    }

    /// Persistent selected state.
    pub const fn selected() -> Self {
        Self {
            base: ControlState::Selected,
            focused: false,
        }
    }

    /// Keyboard-focused resting state.
    pub const fn focused() -> Self {
        Self {
            base: ControlState::Resting,
            focused: true,
        }
    }

    /// Keyboard-focused over a persistent selection.
    pub const fn selected_focused() -> Self {
        Self {
            base: ControlState::Selected,
            focused: true,
        }
    }

    /// Disabled non-interactive state (never focused).
    pub const fn disabled() -> Self {
        Self {
            base: ControlState::Disabled,
            focused: false,
        }
    }
}

/// Resolved visual tokens for one `(ButtonVariant, InteractionState)` pair.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct StateStyle {
    /// Control background color.
    pub bg: Hsla,
    /// Control foreground text/icon color.
    pub fg: Hsla,
    /// Control border color (including focus ring when focused).
    pub border: Hsla,
    /// Control border width (`1px` standard, `2px` when focused).
    pub border_width: Pixels,
    /// Whether this state should accept pointer/keyboard activation.
    pub interactive: bool,
}

/// Resolve [`StateStyle`] for `(tone, state)` in a specific [`DesktopTheme`].
pub fn control_state_style_for(
    theme: DesktopTheme,
    tone: ButtonVariant,
    state: InteractionState,
) -> StateStyle {
    let p = theme.palette();
    let hairline = border_style_for(theme, BorderRole::Hairline).color;
    let emphasis = border_style_for(theme, BorderRole::Emphasis).color;
    let focus_ring = border_style_for(theme, BorderRole::Focus).color;
    let transparent = p.border.opacity(0.0);

    if state.base == ControlState::Disabled {
        let bg = match tone {
            ButtonVariant::Ghost => transparent,
            _ => p.panel,
        };
        let border = match tone {
            ButtonVariant::Ghost => transparent,
            _ => hairline,
        };
        return StateStyle {
            bg,
            fg: p.disabled,
            border,
            border_width: px(1.),
            interactive: false,
        };
    }

    let (bg, fg, border) = match (tone, state.base) {
        (ButtonVariant::Primary, ControlState::Resting) => (p.focus, p.accent, emphasis),
        (ButtonVariant::Primary, ControlState::Hover) => (p.hover, p.body, emphasis),
        (ButtonVariant::Primary, ControlState::Pressed) => (p.pressed, p.body, p.accent),
        (ButtonVariant::Primary, ControlState::Selected) => (p.focus, p.body, p.accent),

        (ButtonVariant::Secondary, ControlState::Resting) => (p.raised, p.body, hairline),
        (ButtonVariant::Secondary, ControlState::Hover) => (p.hover, p.body, hairline),
        (ButtonVariant::Secondary, ControlState::Pressed) => (p.pressed, p.body, p.border),
        (ButtonVariant::Secondary, ControlState::Selected) => (p.focus, p.body, emphasis),

        (ButtonVariant::Ghost, ControlState::Resting) => (transparent, p.body, transparent),
        (ButtonVariant::Ghost, ControlState::Hover) => (p.hover, p.body, transparent),
        (ButtonVariant::Ghost, ControlState::Pressed) => (p.pressed, p.body, transparent),
        (ButtonVariant::Ghost, ControlState::Selected) => (p.focus, p.body, emphasis),

        (ButtonVariant::Danger, ControlState::Resting) => {
            (p.raised, p.error, p.error.opacity(0.55))
        }
        (ButtonVariant::Danger, ControlState::Hover) => (p.diff_removed_bg, p.error, p.error),
        (ButtonVariant::Danger, ControlState::Pressed) => (p.diff_removed_inline, p.body, p.error),
        (ButtonVariant::Danger, ControlState::Selected) => (p.diff_removed_bg, p.body, p.error),
        (_, ControlState::Disabled) => unreachable!(),
    };

    if state.focused {
        StateStyle {
            bg,
            fg,
            border: focus_ring,
            border_width: px(2.),
            interactive: true,
        }
    } else {
        StateStyle {
            bg,
            fg,
            border,
            border_width: px(1.),
            interactive: true,
        }
    }
}

/// Resolve [`StateStyle`] for `(tone, state)` in the currently active theme.
pub fn control_state_style(tone: ButtonVariant, state: InteractionState) -> StateStyle {
    control_state_style_for(active_theme(), tone, state)
}

/// Apply a resolved [`StateStyle`] to a `Div` (background, text color, border, and cursor).
pub fn apply_state(div: Div, tone: ButtonVariant, state: InteractionState) -> Div {
    let style = control_state_style(tone, state);
    let mut styled = div
        .bg(style.bg)
        .text_color(style.fg)
        .border(style.border_width)
        .border_color(style.border);
    if style.interactive {
        styled = styled.cursor_pointer();
    }
    styled
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::appearance::theme::contrast_ratio;

    #[test]
    fn active_control_states_are_distinct_and_readable_across_themes() {
        for theme in DesktopTheme::ALL {
            let p = theme.palette();
            for tone in ButtonVariant::ALL {
                let resting = control_state_style_for(theme, tone, InteractionState::resting());
                let hover = control_state_style_for(theme, tone, InteractionState::hover());
                let pressed = control_state_style_for(theme, tone, InteractionState::pressed());
                let selected = control_state_style_for(theme, tone, InteractionState::selected());
                let focused =
                    control_state_style_for(theme, tone, InteractionState::selected_focused());
                let disabled = control_state_style_for(theme, tone, InteractionState::disabled());

                assert_ne!(
                    hover.bg, pressed.bg,
                    "{theme:?} {tone:?} hover vs pressed bg"
                );
                assert_eq!(focused.border_width, px(2.));
                assert_eq!(focused.border, p.accent);
                assert_eq!(focused.bg, selected.bg);
                assert!(!disabled.interactive);

                for (name, style) in [
                    ("resting", resting),
                    ("hover", hover),
                    ("pressed", pressed),
                    ("selected", selected),
                    ("selected+focused", focused),
                ] {
                    let effective_bg = if style.bg.a < 0.5 { p.panel } else { style.bg };
                    let ratio = contrast_ratio(style.fg, effective_bg);
                    assert!(
                        ratio >= 4.5,
                        "{theme:?} {tone:?} {name} contrast {ratio:.2} < 4.5"
                    );
                }
            }
        }
    }
}
