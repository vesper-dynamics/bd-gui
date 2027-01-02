//! The quick settings look: titled tiles and one fat slider, shared by the
//! shell's popover and the full Settings app so the two cannot drift apart.
use crate::{Icon, Role, TypeScale, card, color, icon_view, row};
use gpui::{
    App, Bounds, DispatchPhase, Div, ElementId, KeyDownEvent, MouseButton, MouseDownEvent,
    MouseMoveEvent, MouseUpEvent, Pixels, SharedString, Window, canvas, div, prelude::*, px,
};
use std::{cell::Cell, ops::RangeInclusive, rc::Rc};

/// Card holding one subject, as a vertical stack.
pub fn tile() -> Div {
    card().p_2().flex().flex_col().gap_1()
}

/// Accent icon and name that open a tile.
pub fn tile_title(icon: Icon, title: impl Into<SharedString>) -> Div {
    row()
        .gap_1()
        .child(icon_view(icon, 15., Role::Accent))
        .child(
            div()
                .text_size(TypeScale::sm())
                .font_weight(gpui::FontWeight::SEMIBOLD)
                .child(title.into()),
        )
}

/// Quiet explanatory line.
pub fn note(text: impl Into<SharedString>) -> Div {
    div()
        .text_size(TypeScale::sm())
        .text_color(color(Role::Muted))
        .child(text.into())
}

type Change = Rc<dyn Fn(u8, &mut Window, &mut App)>;

/// Wide pill slider for a small whole-number range. It reports each new value
/// while dragging; the host decides what to apply and owns the shown value.
/// A changed `id` ends a drag, so include the identity of what it controls.
#[derive(IntoElement)]
pub struct Slider {
    id: ElementId,
    label: SharedString,
    value: u8,
    range: RangeInclusive<u8>,
    step: u8,
    ink: Role,
    wheel: bool,
    change: Option<Change>,
}

/// Slider for `range`, read-only until [`Slider::on_change`] is given.
pub fn slider(
    id: impl Into<ElementId>,
    label: impl Into<SharedString>,
    value: u8,
    range: RangeInclusive<u8>,
) -> Slider {
    Slider {
        id: id.into(),
        label: label.into(),
        value: value.clamp(*range.start(), *range.end()),
        range,
        step: 1,
        ink: Role::Accent,
        wheel: true,
        change: None,
    }
}

impl Slider {
    /// Only offer multiples of `step` above the start of the range.
    pub fn step(mut self, step: u8) -> Self {
        self.step = step.max(1);
        self
    }
    /// Fill color, for example muted while sound is off.
    pub fn ink(mut self, ink: Role) -> Self {
        self.ink = ink;
        self
    }
    /// Enable mouse-wheel adjustment (enabled by default).
    pub fn wheel(mut self) -> Self {
        self.wheel = true;
        self
    }
    /// Explicitly enable or disable mouse-wheel adjustment (for example,
    /// `false` inside densely scrolling pages where wheel should scroll the page).
    pub fn wheel_enabled(mut self, enabled: bool) -> Self {
        self.wheel = enabled;
        self
    }
    /// Receive new values from pointer, keyboard and wheel.
    pub fn on_change(mut self, change: impl Fn(u8, &mut Window, &mut App) + 'static) -> Self {
        self.change = Some(Rc::new(change));
        self
    }
}

/// Track position, and whether a press that started on it is still held.
#[derive(Clone, Default)]
struct Track {
    bounds: Rc<Cell<Bounds<Pixels>>>,
    held: Rc<Cell<bool>>,
}

fn value_at(x: f32, width: f32, range: &RangeInclusive<u8>, step: u8) -> Option<u8> {
    let (start, end) = (f32::from(*range.start()), f32::from(*range.end()));
    let step = f32::from(step);
    (x.is_finite() && width.is_finite() && width > 0.).then(|| {
        let raw = (x / width).clamp(0., 1.) * (end - start);
        (start + (raw / step).round() * step).min(end) as u8
    })
}
fn moved(value: u8, by: f32, range: &RangeInclusive<u8>) -> u8 {
    (f32::from(value) + by).clamp(f32::from(*range.start()), f32::from(*range.end())) as u8
}
fn wheel_steps(delta: gpui::ScrollDelta) -> f32 {
    let y = match delta {
        gpui::ScrollDelta::Lines(p) => p.y * (5. / 3.),
        gpui::ScrollDelta::Pixels(p) => f32::from(p.y) / 8.,
    };
    if !y.is_finite() || y == 0. {
        return 0.;
    }
    y.round().abs().max(1.) * y.signum()
}

impl RenderOnce for Slider {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let track = window
            .use_keyed_state(self.id.clone(), cx, |_, _| Track::default())
            .read(cx)
            .clone();
        let (value, range, step) = (self.value, self.range, self.step);
        let span = f32::from(range.end() - range.start()).max(1.);
        let fill = f32::from(value - range.start()) / span;
        let at = {
            let (track, range) = (track.clone(), range.clone());
            move |x: Pixels| {
                let b = track.bounds.get();
                value_at(
                    f32::from(x - b.left()),
                    f32::from(b.size.width),
                    &range,
                    step,
                )
            }
        };
        let base = div()
            .id(self.id)
            .role(gpui::Role::Slider)
            .aria_label(self.label)
            .aria_min_numeric_value(f64::from(*range.start()))
            .aria_max_numeric_value(f64::from(*range.end()))
            .aria_numeric_value(f64::from(value))
            .relative()
            .flex_1()
            .min_w(px(40.))
            .h(px(28.))
            .flex()
            .items_center()
            .rounded_full()
            .border_1()
            .border_color(color(Role::Accent).opacity(0.))
            .child(
                div()
                    .w_full()
                    .h(px(20.))
                    .rounded_full()
                    .bg(color(Role::Raised))
                    .child(
                        div()
                            .h_full()
                            .rounded_full()
                            .w(gpui::relative(fill))
                            .bg(color(self.ink)),
                    ),
            );
        let Some(change) = self.change else {
            return base;
        };
        let follow = {
            let (track, change, at) = (track.clone(), change.clone(), at.clone());
            move |bounds: Bounds<Pixels>, _: (), window: &mut Window, _: &mut App| {
                track.bounds.set(bounds);
                // Window-wide, so a drag may stray outside the thin track.
                let (held, send, value) = (track.held.clone(), change.clone(), at.clone());
                window.on_mouse_event(move |e: &MouseMoveEvent, phase, w, cx| {
                    if phase != DispatchPhase::Bubble || !held.get() {
                    } else if e.pressed_button != Some(MouseButton::Left) {
                        held.set(false);
                    } else if let Some(v) = value(e.position.x) {
                        send(v, w, cx);
                    }
                });
                let (held, send, value) = (track.held.clone(), change.clone(), at.clone());
                window.on_mouse_event(move |e: &MouseUpEvent, phase, w, cx| {
                    if phase == DispatchPhase::Bubble
                        && held.replace(false)
                        && let Some(v) = value(e.position.x)
                    {
                        send(v, w, cx);
                    }
                });
            }
        };
        let (press, keys, scroll) = (change.clone(), change.clone(), change);
        let key_range = range.clone();
        base.tab_index(0)
            .cursor_pointer()
            .focus_visible(|d| d.border_color(color(Role::Accent)))
            .child(canvas(|_, _, _| (), follow).absolute().inset_0())
            .on_mouse_down(MouseButton::Left, move |e: &MouseDownEvent, w, cx| {
                track.held.set(true);
                if let Some(v) = at(e.position.x) {
                    press(v, w, cx);
                }
            })
            .on_key_down(move |e: &KeyDownEvent, w, cx| {
                let by = f32::from(step.max(5));
                let next = match e.keystroke.key.as_str() {
                    "left" | "down" => moved(value, -by, &key_range),
                    "right" | "up" => moved(value, by, &key_range),
                    "home" => *key_range.start(),
                    "end" => *key_range.end(),
                    _ => return,
                };
                if e.keystroke.modifiers.modified() {
                    return;
                }
                cx.stop_propagation();
                keys(next, w, cx);
            })
            .when(self.wheel, |d| {
                d.on_scroll(move |e, w, cx| {
                    cx.stop_propagation();
                    let by = wheel_steps(e.delta) * f32::from(step);
                    if by != 0. {
                        scroll(moved(value, by, &range), w, cx);
                    }
                })
            })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn pointer_maps_to_clamped_whole_steps() {
        let volume = |x| value_at(x, 200., &(0..=100), 1);
        assert_eq!(volume(50.), Some(25));
        assert_eq!(volume(-50.), Some(0));
        assert_eq!(volume(220.), Some(100));
        assert_eq!(value_at(10., 0., &(0..=100), 1), None);
        let scale = |x| value_at(x, 70., &(80..=150), 5);
        assert_eq!(scale(0.), Some(80));
        assert_eq!(scale(21.), Some(100));
        assert_eq!(scale(500.), Some(150));
    }
    #[test]
    fn wheel_moves_visibly_and_stays_in_range() {
        let lines = |y| wheel_steps(gpui::ScrollDelta::Lines(gpui::point(0., y)));
        assert_eq!(moved(55, lines(3.), &(0..=100)), 60);
        assert_eq!(moved(3, lines(-3.), &(0..=100)), 0);
        assert_eq!(moved(98, lines(6.), &(0..=100)), 100);
        assert_eq!(lines(0.1), 1.);
        assert_eq!(lines(f32::NAN), 0.);
    }
}
