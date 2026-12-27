//! Explicit action binding and keyboard traversal. Widgets never perform host
//! operations on their own. GPUI synthesizes Enter/Space clicks for focused elements.

use crate::{ButtonVariant, Role, TypeScale, button_variant, color};
use gpui::{
    App, ClickEvent, CursorStyle, Div, SharedString, Stateful, Window, div, prelude::*, px,
};

/// Availability of an action, supplied by the host.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ActionAvailability {
    /// May be invoked by a deliberate pointer, keyboard or accessibility click.
    Ready,
    /// Not available. No activation listener or tab stop is installed.
    Disabled,
    /// Work is already underway. No activation listener or tab stop is installed.
    Busy,
}

impl ActionAvailability {
    /// Whether the control may accept user activation.
    pub const fn can_activate(self) -> bool {
        matches!(self, Self::Ready)
    }
}

/// An accessible, keyboard-focusable action with an explicit callback.
///
/// Disabled/busy controls never register the callback. GPUI's native click
/// synthesis handles Enter/Space on release and accessibility activation.
/// Host code must still check authorization and current state at execution.
pub fn action_button(
    id: &'static str,
    label: impl Into<SharedString>,
    variant: ButtonVariant,
    availability: ActionAvailability,
    on_activate: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
) -> Stateful<Div> {
    let label = label.into();
    if availability.can_activate() {
        button_variant(id, label, variant)
            .border_1()
            .border_color(color(Role::Border))
            .tab_index(0)
            .focus_visible(|style| style.border_color(color(Role::Accent)))
            .on_click(on_activate)
    } else {
        let suffix = match availability {
            ActionAvailability::Disabled => "unavailable",
            ActionAvailability::Busy => "busy",
            ActionAvailability::Ready => unreachable!(),
        };
        // No native focus or click handler for inactive controls.
        div()
            .id(id)
            .role(gpui::Role::Button)
            .aria_label(format!("{label} ({suffix})"))
            .cursor(CursorStyle::Arrow)
            .flex_none()
            .px_3()
            .py_1()
            .rounded_md()
            .border_1()
            .border_color(color(Role::Border))
            .bg(color(Role::Raised))
            .text_color(color(Role::Disabled))
            .text_size(TypeScale::BASE)
            .line_height(px(20.))
            .child(label)
    }
}

/// Add ordinary Tab/Shift+Tab traversal to a container. Unrelated keystrokes
/// and already handled events remain with the host/editor. Use at a form or
/// window root whose children opt into tab stops.
pub fn keyboard_group<T: InteractiveElement>(root: T) -> T {
    root.tab_group().on_key_down(|event, window, cx| {
        let keys = &event.keystroke;
        let m = &keys.modifiers;
        if keys.key == "tab"
            && !(m.control || m.alt || m.platform || m.function)
            && !window.default_prevented()
        {
            if m.shift {
                window.focus_prev(cx);
            } else {
                window.focus_next(cx);
            }
            window.prevent_default();
            cx.stop_propagation();
        }
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn availability_is_deliberate() {
        assert!(ActionAvailability::Ready.can_activate());
        assert!(!ActionAvailability::Busy.can_activate());
        assert!(!ActionAvailability::Disabled.can_activate());
    }
}
