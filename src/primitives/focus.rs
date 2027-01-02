//! Keyboard navigation, accessibility roles, focus rings, and focus continuity.

use crate::appearance::{BorderRole, border_style};
use gpui::{
    App, Div, ElementId, FocusHandle, InteractiveElement, Role as A11yRole, SharedString, Stateful,
    StatefulInteractiveElement, Styled, Window, div,
};

pub use super::actions::{ActionAvailability, keyboard_group};
pub use bd_ui::Focus;
pub use gpui::{FocusHandle as NativeFocusHandle, Focusable, Role as AccessibilityRole};

/// Direction of keyboard focus traversal.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FocusDirection {
    /// Advance to the next tab stop.
    Next,
    /// Move back to the previous tab stop.
    Previous,
}

/// Captures the currently focused element before opening a transient popover, menu,
/// or contextual overlay, and restores focus cleanly when it dismisses.
#[derive(Debug, Clone, Default)]
pub struct FocusReturn {
    previous: Option<FocusHandle>,
}

impl FocusReturn {
    /// Capture the currently focused handle from `window`, if any.
    pub fn capture(window: &Window, cx: &App) -> Self {
        Self {
            previous: window.focused(cx),
        }
    }

    /// Whether a previous focus target was captured.
    pub fn has_target(&self) -> bool {
        self.previous.is_some()
    }

    /// Restore focus to the captured handle, consuming it. Returns `true` if a target existed.
    pub fn restore(&mut self, window: &mut Window, cx: &mut App) -> bool {
        if let Some(handle) = self.previous.take() {
            window.focus(&handle, cx);
            true
        } else {
            false
        }
    }
}

/// Apply the canonical `2px` keyboard focus ring (`appearance::BorderRole::Focus`)
/// to any stateful interactive element.
pub fn focus_ring<E: StatefulInteractiveElement + Styled>(element: E) -> E {
    let ring = border_style(BorderRole::Focus);
    element.focus_visible(move |style| style.border(ring.width).border_color(ring.color))
}

/// Create an accessible, keyboard-focusable primitive container with an explicit
/// accessibility role, name, tab stop, and visible focus ring.
pub fn focusable_region(
    id: impl Into<ElementId>,
    role: A11yRole,
    label: impl Into<SharedString>,
) -> Stateful<Div> {
    focus_ring(
        div()
            .id(id)
            .role(role)
            .aria_label(label.into())
            .tab_index(0),
    )
}
