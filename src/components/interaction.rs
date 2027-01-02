//! Native adapters for renderer-neutral interaction models. No host effects.
use crate::{
    ActionAvailability, FocusDirection, Role, color, keyboard_group, modal_backdrop, modal_card,
    row, tab_direction,
};
use bd_ui::command::{Chord, Modifiers, Registry};
use gpui::{
    App, Div, ElementId, FocusHandle, IntoElement, KeyDownEvent, SharedString, Stateful,
    UniformList, UniformListScrollHandle, Window, deferred, div, prelude::*, px, uniform_list,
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

/// An in-window modal scope.
///
/// [`ModalScope::over`] keeps the work visible and inert behind the dialog and is the
/// standard presentation. [`ModalScope::dialog`] builds the dialog alone, for hosts
/// that render it *instead of* their content.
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
    /// Whether the dialog is active.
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
    /// Present the dialog over `background`, which stays rendered with its state,
    /// scroll position and live updates intact but receives no input.
    ///
    /// Pointer events stop at the scrim, Tab stays inside the dialog, and shortcuts
    /// the dialog leaves unhandled do not reach the host's outer key handlers. Plain
    /// typed characters still bubble, because text entry depends on it; a host that
    /// binds bare letters on an ancestor checks [`ModalScope::is_open`].
    ///
    /// Render `background` alone when the scope is closed. Escape requests
    /// cancellation; the host calls [`ModalScope::close`] and notifies.
    pub fn over(
        &self,
        background: impl IntoElement,
        title: impl Into<SharedString>,
        width: f32,
        content: impl IntoElement,
        on_cancel: impl Fn(&KeyDownEvent, &mut Window, &mut App) + 'static,
    ) -> Div {
        let focus = self.focus.clone();
        // Deferred at the popover layer: above any surface the background left open,
        // below menus opened from the dialog itself.
        let layer = div()
            .absolute()
            .inset_0()
            .on_key_down(move |event, window, cx| {
                if window.default_prevented() || event.prefer_character_input {
                    return;
                }
                if let Some(direction) = tab_direction(event) {
                    cycle_within(&focus, direction, window, cx);
                    window.prevent_default();
                    cx.stop_propagation();
                } else if is_command(event) {
                    cx.stop_propagation();
                }
            })
            .child(self.surface(title.into(), width, content, on_cancel));
        div()
            .relative()
            .size_full()
            .child(background)
            .child(deferred(layer).with_priority(1))
    }

    /// Build the dialog alone. Escape is a cancellation request to the host.
    /// The host must call close and notify after handling it.
    pub fn dialog(
        &self,
        title: impl Into<SharedString>,
        width: f32,
        content: impl IntoElement,
        on_cancel: impl Fn(&KeyDownEvent, &mut Window, &mut App) + 'static,
    ) -> Div {
        keyboard_group(div().size_full()).child(self.surface(
            title.into(),
            width,
            content,
            on_cancel,
        ))
    }

    fn surface(
        &self,
        title: SharedString,
        width: f32,
        content: impl IntoElement,
        on_cancel: impl Fn(&KeyDownEvent, &mut Window, &mut App) + 'static,
    ) -> Stateful<Div> {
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
            .child(modal_backdrop().child(modal_card(title, width).child(content)))
    }
}

/// Whether a key press is a command rather than text entry.
fn is_command(event: &KeyDownEvent) -> bool {
    let m = &event.keystroke.modifiers;
    m.control || m.alt || m.platform || m.function || event.keystroke.key_char.is_none()
}

/// Move to the next tab stop inside `scope`, passing over the inert background.
fn cycle_within(scope: &FocusHandle, direction: FocusDirection, window: &mut Window, cx: &mut App) {
    let mut first = None;
    loop {
        match direction {
            FocusDirection::Next => window.focus_next(cx),
            FocusDirection::Previous => window.focus_prev(cx),
        }
        let focused = window.focused(cx);
        let inside = focused
            .as_ref()
            .is_some_and(|f| f != scope && scope.contains(f, window));
        if inside {
            return;
        }
        // A full lap without a stop in the dialog: keep focus on the dialog itself.
        if focused.is_none() || focused == first {
            window.focus(scope, cx);
            return;
        }
        first = first.or(focused);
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
