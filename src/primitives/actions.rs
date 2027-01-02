//! Explicit action binding and keyboard traversal. Widgets never perform host
//! operations on their own. GPUI synthesizes Enter/Space clicks for focused elements.

use crate::{ButtonVariant, Role, TypeScale, button, color};
use gpui::{
    App, ClickEvent, CursorStyle, Div, ElementId, SharedString, Stateful, Window, div, prelude::*,
    px,
};

pub use bd_ui::command::Availability as ActionAvailability;

/// An accessible, keyboard-focusable action with an explicit callback.
///
/// Disabled/busy controls never register the callback. GPUI's native click
/// synthesis handles Enter/Space on release and accessibility activation.
/// Host code must still check authorization and current state at execution.
pub fn action_button(
    id: impl Into<ElementId>,
    label: impl Into<SharedString>,
    variant: ButtonVariant,
    availability: ActionAvailability,
    on_activate: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
) -> Stateful<Div> {
    let label = label.into();
    if availability.can_activate() {
        button(id, label, variant).on_click(on_activate)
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
            .aria_label(label.clone())
            .aria_description(suffix)
            .a11y_synthetic_children(move |builder| {
                builder.parent_node().set_disabled();
                if availability == ActionAvailability::Busy {
                    builder.parent_node().set_busy();
                }
            })
            .cursor(CursorStyle::Arrow)
            .flex_none()
            .px_3()
            .py_1()
            .rounded_lg()
            .border_1()
            .border_color(color(Role::Border).opacity(0.0))
            .when(variant != ButtonVariant::Ghost, |d| {
                d.bg(color(Role::Raised).opacity(0.6))
            })
            .text_color(color(Role::Disabled))
            .text_size(TypeScale::base())
            .line_height(crate::scale_font(px(20.)))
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
            && !event.prefer_character_input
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
