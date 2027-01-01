//! Reusable inline menu strip: one header slot, shared interaction, host-owned actions.
use crate::{HeaderMenuState, Icon, header_menu_group_button, icon_button, row};
use gpui::{App, Div, IntoElement, Pixels, Stateful, Window, prelude::*, px};
use std::rc::Rc;

/// Interaction emitted by an inline header menu.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum HeaderMenuIntent {
    /// Expand the named groups, or collapse them back to the ordinary header.
    Toggle,
    /// Open or close the selected group.
    ToggleGroup(usize),
    /// Switch to a hovered group while a dropdown is already open.
    HoverGroup(usize),
    /// Collapse the groups and close their dropdown.
    Dismiss,
}

impl HeaderMenuState {
    /// Apply an interaction. Returns true when the menu collapses so the host
    /// can restore focus to its work surface.
    pub fn apply(&mut self, intent: HeaderMenuIntent) -> bool {
        let was_expanded = self.is_expanded();
        match intent {
            HeaderMenuIntent::Toggle => self.toggle(),
            HeaderMenuIntent::ToggleGroup(index) => self.toggle_group(index),
            HeaderMenuIntent::HoverGroup(index) => self.hover_group(index),
            HeaderMenuIntent::Dismiss => self.dismiss(),
        }
        was_expanded && !self.is_expanded()
    }
}

/// A hamburger and one allocated header slot. The slot presents either the
/// host's ordinary context or its named menu groups, never both. Its width
/// excludes the hamburger; the host chooses it for the available header space.
/// Unrelated header controls stay outside this region. Menu content and the
/// anchored dropdown are supplied by the host using the shared menu container.
///
/// The callback applies the intent to the host's state and restores focus
/// when `HeaderMenuState::apply` reports collapse. Escape within the region
/// emits dismissal; hosts can use the same intent for outside clicks or
/// Escape from the work surface.
pub fn header_menu_region(
    id: &'static str,
    slot_width: Pixels,
    state: &HeaderMenuState,
    labels: &[&str],
    collapsed: impl IntoElement,
    on_intent: impl Fn(&HeaderMenuIntent, &mut Window, &mut App) + 'static,
) -> Stateful<Div> {
    let callback = Rc::new(on_intent);
    let expanded = state.is_expanded();
    let toggle = callback.clone();
    let escape = callback.clone();
    let mut slot = row().id("content").w(slot_width).min_w(px(0.)).flex_none();
    if expanded {
        let mut groups = row().flex_none().gap_1();
        for (index, label) in labels.iter().enumerate() {
            let click = callback.clone();
            let hover = callback.clone();
            groups = groups.child(
                header_menu_group_button(
                    ("group", index),
                    label.to_string(),
                    state.active_group == Some(index),
                )
                .on_hover(move |over, window, cx| {
                    if *over {
                        hover(&HeaderMenuIntent::HoverGroup(index), window, cx);
                    }
                })
                .on_click(move |_, window, cx| {
                    click(&HeaderMenuIntent::ToggleGroup(index), window, cx);
                }),
            );
        }
        slot = slot.overflow_x_scroll().child(groups);
    } else {
        slot = slot.overflow_hidden().child(collapsed);
    }

    row()
        .id(id)
        .flex_none()
        .gap_1()
        .child(
            icon_button("toggle", Icon::Menu, "Menu", expanded)
                .on_click(move |_, window, cx| toggle(&HeaderMenuIntent::Toggle, window, cx)),
        )
        .child(slot)
        .on_key_down(move |event, window, cx| {
            if expanded && event.keystroke.key == "escape" && !window.default_prevented() {
                escape(&HeaderMenuIntent::Dismiss, window, cx);
                window.prevent_default();
                cx.stop_propagation();
            }
        })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn intent_lifecycle_preserves_open_group_and_reports_collapse() {
        let mut state = HeaderMenuState::default();
        assert!(!state.apply(HeaderMenuIntent::Toggle));
        assert!(state.is_expanded());
        assert!(!state.apply(HeaderMenuIntent::HoverGroup(1)));
        assert_eq!(state.active_group, None);
        state.apply(HeaderMenuIntent::ToggleGroup(0));
        state.apply(HeaderMenuIntent::HoverGroup(1));
        assert_eq!(state.active_group, Some(1));
        state.apply(HeaderMenuIntent::ToggleGroup(1));
        assert_eq!(state.active_group, None);
        assert!(state.apply(HeaderMenuIntent::Dismiss));
        assert!(!state.is_expanded());
        assert!(!state.apply(HeaderMenuIntent::Dismiss));
    }
}
