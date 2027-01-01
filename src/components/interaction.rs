//! Native adapters for renderer-neutral interaction models. No host effects.
use crate::{ActionAvailability, Role, color, keyboard_group, modal_backdrop, modal_card, row};
use bd_ui::command::{Chord, Modifiers, Registry};
use gpui::{
    App, Div, ElementId, FocusHandle, IntoElement, KeyDownEvent, SharedString, Stateful,
    UniformList, UniformListScrollHandle, Window, div, prelude::*, px, uniform_list,
};
use std::rc::Rc;

/// Convert one deliberate key press to a shared shortcut. Held keys and
/// character-input events are not shortcut intents.
pub fn shortcut(event: &KeyDownEvent) -> Option<Chord> {
    if event.is_held || event.prefer_character_input {
        return None;
    }
    let m = &event.keystroke.modifiers;
    if m.function {
        return None;
    }
    Chord::new(
        &event.keystroke.key,
        Modifiers {
            ctrl: m.control,
            alt: m.alt,
            shift: m.shift,
            super_key: m.platform,
        },
    )
}

/// An in-window modal scope. Render *only* the modal while active, so
/// underlying controls and key handlers do not participate in the focus tree.
pub struct ModalScope {
    focus: FocusHandle,
    previous: Option<FocusHandle>,
    open: bool,
}
impl ModalScope {
    /// Allocate a dedicated focus anchor, separate from the background view.
    pub fn new(cx: &mut App) -> Self {
        Self {
            focus: cx.focus_handle(),
            previous: None,
            open: false,
        }
    }
    /// Whether the host must render the modal instead of its normal content.
    pub fn is_open(&self) -> bool {
        self.open
    }
    /// Open once and move focus to the dialog's anchor.
    pub fn open(&mut self, window: &mut Window, cx: &mut App) {
        if !self.open {
            self.previous = window.focused(cx);
            self.open = true;
            window.focus(&self.focus, cx);
        }
    }
    /// Close and restore the previous focus handle if it still exists.
    pub fn close(&mut self, window: &mut Window, cx: &mut App) {
        if self.open {
            self.open = false;
            if let Some(previous) = self.previous.take() {
                window.focus(&previous, cx);
            }
        }
    }
    /// Build the dialog. Escape is a cancellation request to the host.
    /// The host must call close and notify after handling it.
    pub fn dialog(
        &self,
        title: impl Into<SharedString>,
        width: f32,
        content: impl IntoElement,
        on_cancel: impl Fn(&KeyDownEvent, &mut Window, &mut App) + 'static,
    ) -> Div {
        let title: SharedString = title.into();
        keyboard_group(div().size_full()).child(
            div()
                .id("modal-scope")
                .role(gpui::Role::Dialog)
                .aria_label(title.clone())
                .a11y_synthetic_children(|builder| builder.parent_node().set_modal())
                .size_full()
                .track_focus(&self.focus)
                .on_key_down(move |event, window, cx| {
                    if event.keystroke.key == "escape"
                        && !event.prefer_character_input
                        && !window.default_prevented()
                    {
                        window.prevent_default();
                        cx.stop_propagation();
                        on_cancel(event, window, cx);
                    }
                })
                .child(modal_backdrop().child(modal_card(title, width).child(content))),
        )
    }
}

/// Menu from a shared registry. Actions are revalidated by the host when
/// invoked, because availability can change between painting and clicking.
pub fn command_menu<A: Copy + Eq + 'static>(
    registry: &Registry<A>,
    on_intent: impl Fn(A, &mut Window, &mut App) + 'static,
) -> Div {
    let callback = Rc::new(on_intent);
    let mut menu = div().flex().flex_col().gap_1();
    for (index, entry) in registry.entries().iter().enumerate() {
        let action = entry.action;
        let ready = entry.availability == ActionAvailability::Ready;
        let invoke = callback.clone();
        menu = menu.child(
            div()
                .id(("command-menu", index))
                .role(gpui::Role::Button)
                .aria_label(entry.label)
                .aria_description(entry.description)
                .when(!ready, |d| {
                    d.a11y_synthetic_children(|builder| builder.parent_node().set_disabled())
                })
                .px_3()
                .py_2()
                .rounded_md()
                .text_color(color(if ready { Role::Body } else { Role::Disabled }))
                .child(
                    row().justify_between().child(entry.label).child(
                        div()
                            .text_color(color(Role::Muted))
                            .child(entry.description),
                    ),
                )
                .when(ready, |d| {
                    d.tab_index(0)
                        .cursor_pointer()
                        .focus_visible(|s| s.bg(color(Role::Focus)))
                        .hover(|s| s.bg(color(Role::Hover)))
                        .on_click(move |_, w, cx| invoke(action, w, cx))
                }),
        );
    }
    menu
}

/// Virtualized uniform-height rows. The data source renders only GPUI's
/// requested range; no element or clone per off-screen item.
pub fn virtual_list<R: IntoElement + 'static>(
    id: impl Into<ElementId>,
    count: usize,
    scroll: &UniformListScrollHandle,
    render: impl Fn(usize, &mut Window, &mut App) -> R + 'static,
) -> UniformList {
    uniform_list(id, count, move |range, w, cx| {
        range.map(|i| render(i, w, cx)).collect()
    })
    .track_scroll(scroll)
    .size_full()
}

/// Common keyboard-focusable virtual row with a visible and accessible selection state.
pub fn selectable_row(
    id: impl Into<ElementId>,
    selected: bool,
    label: impl Into<SharedString>,
) -> Stateful<Div> {
    let label = label.into();
    div()
        .id(id)
        .role(gpui::Role::Button)
        .aria_label(label.clone())
        .aria_selected(selected)
        .tab_index(0)
        .h(crate::scale_font(px(28.)))
        .px_2()
        .flex()
        .items_center()
        .gap_2()
        .cursor_pointer()
        .text_color(color(Role::Body))
        .when(selected, |d| d.bg(color(Role::Focus)))
        .hover(|d| d.bg(color(Role::Hover)))
        .focus_visible(|d| d.border_1().border_color(color(Role::Accent)))
        .child(label)
}
