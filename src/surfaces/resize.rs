//! Draggable, keyboard-operable edge between two regions.

use crate::{appearance::color, surfaces::workspace::SplitAxis};
use bd_theme::Role;
use gpui::{
    App, CursorStyle, DispatchPhase, ElementId, KeyDownEvent, MouseButton, MouseDownEvent,
    MouseMoveEvent, MouseUpEvent, Pixels, Point, Window, canvas, div, prelude::*, px,
};
use std::{cell::Cell, rc::Rc};

type Measure = Rc<dyn Fn(Point<Pixels>) -> f32>;
type Change = Rc<dyn Fn(f32, &mut Window, &mut App)>;

/// Resize edge reporting a value derived from the pointer position. The owner decides
/// what the value means, clamps it, and supplies it again on the next render.
#[derive(IntoElement)]
pub(super) struct ResizeHandle {
    id: &'static str,
    label: &'static str,
    axis: SplitAxis,
    value: f32,
    key_step: f32,
    measure: Measure,
    change: Change,
}

impl ResizeHandle {
    /// `axis` is the direction the edge moves in. Right or Down adds `key_step`.
    pub(super) fn new(
        id: &'static str,
        label: &'static str,
        axis: SplitAxis,
        value: f32,
        key_step: f32,
        measure: impl Fn(Point<Pixels>) -> f32 + 'static,
        change: impl Fn(f32, &mut Window, &mut App) + 'static,
    ) -> Self {
        Self {
            id,
            label,
            axis,
            value,
            key_step,
            measure: Rc::new(measure),
            change: Rc::new(change),
        }
    }
}

impl RenderOnce for ResizeHandle {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        // Distance between the pointer and the edge at press time, so it never jumps.
        let grab: Rc<Cell<Option<f32>>> = window
            .use_keyed_state((ElementId::from(self.id), "grab"), cx, |_, _| {
                Rc::new(Cell::new(None))
            })
            .read(cx)
            .clone();
        let (value, step) = (self.value, self.key_step);
        let horizontal = self.axis == SplitAxis::Horizontal;
        let (back, forward) = if horizontal {
            ("left", "right")
        } else {
            ("up", "down")
        };
        let (held, press_at) = (grab.clone(), self.measure.clone());
        let (follow_at, follow) = (self.measure, self.change.clone());
        let keys = self.change;
        div()
            .id(self.id)
            .role(gpui::Role::Splitter)
            .aria_label(self.label)
            .aria_numeric_value(f64::from(value))
            .tab_index(0)
            .flex_none()
            .occlude()
            .map(|d| {
                if horizontal {
                    d.w(px(5.)).h_full().cursor(CursorStyle::ResizeLeftRight)
                } else {
                    d.h(px(5.)).w_full().cursor(CursorStyle::ResizeUpDown)
                }
            })
            .hover(|d| d.bg(color(Role::Focus)))
            .focus_visible(|d| d.bg(color(Role::Accent)))
            .when(grab.get().is_some(), |d| d.bg(color(Role::Accent)))
            .on_mouse_down(
                MouseButton::Left,
                move |event: &MouseDownEvent, window, cx| {
                    held.set(Some(press_at(event.position) - value));
                    // Resizing must not take focus from the work.
                    window.prevent_default();
                    cx.stop_propagation();
                    window.refresh();
                },
            )
            .on_key_down(move |event: &KeyDownEvent, window, cx| {
                let key = event.keystroke.key.as_str();
                let by = match key {
                    _ if event.keystroke.modifiers.modified() => return,
                    _ if key == back => -step,
                    _ if key == forward => step,
                    _ => return,
                };
                window.prevent_default();
                cx.stop_propagation();
                keys(value + by, window, cx);
            })
            .child(
                canvas(
                    |_, _, _| (),
                    move |_, (), window, _| {
                        // Window-wide, so the drag continues outside the thin edge.
                        let held = grab.clone();
                        window.on_mouse_event(move |event: &MouseMoveEvent, phase, window, cx| {
                            let Some(offset) = held.get() else { return };
                            if phase != DispatchPhase::Capture {
                                return;
                            }
                            if event.pressed_button == Some(MouseButton::Left) {
                                follow(follow_at(event.position) - offset, window, cx);
                            } else {
                                held.set(None);
                                window.refresh();
                            }
                        });
                        window.on_mouse_event(move |_: &MouseUpEvent, phase, window, _| {
                            if phase == DispatchPhase::Capture && grab.take().is_some() {
                                window.refresh();
                            }
                        });
                    },
                )
                .absolute()
                .inset_0(),
            )
    }
}
