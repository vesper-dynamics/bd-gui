//! Reusable inline menu strip: one header slot, shared interaction, host-owned actions.
use crate::{
    AnchorBounds, HEADER_HEIGHT, HeaderMenuState, Icon, Space, header_menu_group_button,
    icon_button, row,
};
use gpui::{
    AnyElement, App, Div, ElementId, IntoElement, MouseDownEvent, Pixels, Stateful, Window,
    anchored, deferred, div, prelude::*, px,
};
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
/// Unrelated header controls stay outside this region. The host places its own
/// dropdown; [`attached_header_menu`] attaches the dropdown to its group instead.
///
/// The callback applies the intent to the host's state and restores focus
/// when `HeaderMenuState::apply` reports collapse. Escape within the region
/// emits dismissal; hosts can use the same intent for outside clicks or
/// Escape from the work surface.
pub fn header_menu_region(
    id: impl Into<ElementId>,
    slot_width: Pixels,
    state: &HeaderMenuState,
    labels: &[&str],
    collapsed: impl IntoElement,
    on_intent: impl Fn(&HeaderMenuIntent, &mut Window, &mut App) + 'static,
) -> Stateful<Div> {
    let labels: Vec<_> = labels.iter().map(ToString::to_string).collect();
    build_region(
        id.into(),
        slot_width,
        state,
        &labels,
        collapsed,
        None,
        Rc::new(on_intent),
    )
}

/// [`header_menu_region`] with its dropdown attached to the open group.
///
/// Build `dropdown` from [`crate::header_menu_dropdown`] for `state.active_group`.
/// It opens under that group wherever the group is painted, stays inside the window,
/// and scrolls when tall. A click outside emits [`HeaderMenuIntent::Dismiss`] and
/// still reaches whatever was clicked, so no backdrop is needed.
pub fn attached_header_menu(
    id: impl Into<ElementId>,
    slot_width: Pixels,
    state: &HeaderMenuState,
    labels: &[&str],
    collapsed: impl IntoElement,
    dropdown: Option<impl IntoElement>,
    on_intent: impl Fn(&HeaderMenuIntent, &mut Window, &mut App) + 'static,
) -> HeaderMenu {
    HeaderMenu {
        id: id.into(),
        slot_width,
        state: state.clone(),
        labels: labels.iter().map(ToString::to_string).collect(),
        collapsed: collapsed.into_any_element(),
        dropdown: dropdown.map(IntoElement::into_any_element),
        on_intent: Rc::new(on_intent),
    }
}

type OnIntent = Rc<dyn Fn(&HeaderMenuIntent, &mut Window, &mut App)>;

/// Element returned by [`attached_header_menu`].
#[derive(IntoElement)]
pub struct HeaderMenu {
    id: ElementId,
    slot_width: Pixels,
    state: HeaderMenuState,
    labels: Vec<String>,
    collapsed: AnyElement,
    dropdown: Option<AnyElement>,
    on_intent: OnIntent,
}

impl RenderOnce for HeaderMenu {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let region = window
            .use_keyed_state((self.id.clone(), "bounds"), cx, |_, _| {
                AnchorBounds::default()
            })
            .read(cx)
            .clone();
        let expanded = self.state.is_expanded();
        let open = self.state.active_group.is_some() && self.dropdown.is_some();
        let max_height = window.viewport_size().height - px(HEADER_HEIGHT) - Space::LG;
        let (inside, dismiss) = (region.clone(), self.on_intent.clone());
        let dropdown = self.dropdown.filter(|_| expanded).map(|content| {
            deferred(
                anchored().snap_to_window_with_margin(Space::SM).child(
                    div()
                        .id("header-menu-dropdown")
                        .max_h(max_height.max(px(0.)))
                        .overflow_y_scroll()
                        .occlude()
                        .on_mouse_down_out(move |event: &MouseDownEvent, window, cx| {
                            // The strip handles its own clicks, such as switching groups.
                            if !inside.get().is_some_and(|b| b.contains(&event.position)) {
                                dismiss(&HeaderMenuIntent::Dismiss, window, cx);
                            }
                        })
                        .child(content),
                ),
            )
            .with_priority(1)
            .into_any_element()
        });
        let outside = self.on_intent.clone();
        region.track(
            build_region(
                self.id,
                self.slot_width,
                &self.state,
                &self.labels,
                self.collapsed,
                dropdown,
                self.on_intent,
            )
            .when(expanded && !open, |strip| {
                strip.on_mouse_down_out(move |_, window, cx| {
                    outside(&HeaderMenuIntent::Dismiss, window, cx)
                })
            }),
        )
    }
}

fn build_region(
    id: ElementId,
    slot_width: Pixels,
    state: &HeaderMenuState,
    labels: &[String],
    collapsed: impl IntoElement,
    mut dropdown: Option<AnyElement>,
    callback: OnIntent,
) -> Stateful<Div> {
    let expanded = state.is_expanded();
    let toggle = callback.clone();
    let escape = callback.clone();
    let mut slot = row().id("content").w(slot_width).min_w(px(0.)).flex_none();
    if expanded {
        let mut groups = row().flex_none().gap_1();
        for (index, label) in labels.iter().enumerate() {
            let click = callback.clone();
            let hover = callback.clone();
            let active = state.active_group == Some(index);
            let button = header_menu_group_button(("group", index), label.clone(), active)
                .on_hover(move |over, window, cx| {
                    if *over {
                        hover(&HeaderMenuIntent::HoverGroup(index), window, cx);
                    }
                })
                .on_click(move |_, window, cx| {
                    click(&HeaderMenuIntent::ToggleGroup(index), window, cx);
                });
            let below = dropdown.take_if(|_| active).map(|menu| {
                div()
                    .absolute()
                    .left_0()
                    .top_full()
                    .pt(Space::XS)
                    .child(menu)
            });
            groups = groups.child(div().relative().flex_none().child(button).children(below));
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
