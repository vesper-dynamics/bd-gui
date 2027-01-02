//! Precision rotary parameter knob supporting drag, wheel, keyboard, and double-click reset.

use crate::{
    appearance::{Shape, Space, TextRole, apply_text, color},
    primitives::{focus::focus_ring, input::wheel_step},
};
use bd_theme::Role;
use gpui::{
    App, Div, ElementId, KeyDownEvent, MouseButton, MouseDownEvent, MouseMoveEvent, PathBuilder,
    ScrollEvent, SharedString, Stateful, Window, canvas, div, point, prelude::*, px,
};
use std::{cell::Cell, rc::Rc};

/// Step a precision parameter value cleanly with coarse or fine increments.
pub fn step_parameter(value: f64, delta: f64, range: (f64, f64)) -> f64 {
    let (lo, hi) = if range.0 <= range.1 {
        range
    } else {
        (range.1, range.0)
    };
    let cur = if value.is_finite() { value } else { lo };
    let d = if delta.is_finite() { delta } else { 0. };
    (cur + d).clamp(lo, hi)
}

/// Precision rotary parameter control supporting vertical drag (Shift for fine),
/// wheel adjustment, double-click reset, and keyboard arrows.
#[allow(clippy::too_many_arguments)]
pub fn precision_knob(
    id: impl Into<ElementId>,
    label: impl Into<SharedString>,
    value: f64,
    range: (f64, f64),
    default_value: f64,
    unit: &'static str,
    fine_step: f64,
    on_change: impl Fn(f64, &mut Window, &mut App) + 'static,
) -> Stateful<Div> {
    let label: SharedString = label.into();
    let (lo, hi) = if range.0 <= range.1 {
        range
    } else {
        (range.1, range.0)
    };
    let val = if value.is_finite() {
        value.clamp(lo, hi)
    } else {
        lo
    };
    let frac = if hi > lo {
        ((val - lo) / (hi - lo)) as f32
    } else {
        0.
    };
    let coarse = (hi - lo) / 24.;
    let fine = if fine_step.is_finite() && fine_step > 0. {
        fine_step
    } else {
        coarse / 5.
    };
    let drag_y = Rc::new(Cell::new(None::<(f32, f64)>));
    let drag_down = drag_y.clone();
    let drag_move = drag_y;
    let cb = Rc::new(on_change);
    let cb_reset = cb.clone();
    let cb_move = cb.clone();
    let cb_key = cb.clone();
    let cb_wheel = cb;

    let track_ink = color(Role::Border).opacity(0.5);
    let active_ink = color(Role::Accent);
    let formatted = if unit.is_empty() {
        format!("{val:.1}")
    } else {
        format!("{val:.1} {unit}")
    };

    focus_ring(
        div()
            .id(id)
            .role(gpui::Role::Slider)
            .aria_label(label.clone())
            .aria_value(formatted.clone())
            .tab_index(0)
            .cursor_pointer()
            .flex()
            .flex_col()
            .items_center()
            .gap(Space::XXS)
            .p(Space::XS)
            .rounded(Shape::md())
            .on_mouse_down(MouseButton::Left, move |ev: &MouseDownEvent, w, cx| {
                if ev.click_count == 2 {
                    cb_reset(default_value.clamp(lo, hi), w, cx);
                    drag_down.set(None);
                } else {
                    drag_down.set(Some((f32::from(ev.position.y), val)));
                }
            })
            .on_mouse_move(move |ev: &MouseMoveEvent, w, cx| {
                if ev.pressed_button == Some(MouseButton::Left)
                    && let Some((start_y, start_val)) = drag_move.get()
                {
                    let dy = f64::from(start_y - f32::from(ev.position.y));
                    let sensitivity = if ev.modifiers.shift { 600. } else { 150. };
                    let next = step_parameter(start_val, (dy / sensitivity) * (hi - lo), (lo, hi));
                    cb_move(next, w, cx);
                }
            })
            .on_scroll(move |ev: &ScrollEvent, w, cx| {
                let s = wheel_step(ev.delta, px(20.));
                if s != 0. {
                    cx.stop_propagation();
                    let step = if ev.modifiers.shift { fine } else { coarse };
                    cb_wheel(step_parameter(val, f64::from(s) * step, (lo, hi)), w, cx);
                }
            })
            .on_key_down(move |ev: &KeyDownEvent, w, cx| {
                let step = if ev.keystroke.modifiers.shift {
                    fine
                } else {
                    coarse
                };
                match ev.keystroke.key.as_str() {
                    "up" | "right" => {
                        cx.stop_propagation();
                        cb_key(step_parameter(val, step, (lo, hi)), w, cx);
                    }
                    "down" | "left" => {
                        cx.stop_propagation();
                        cb_key(step_parameter(val, -step, (lo, hi)), w, cx);
                    }
                    _ => {}
                }
            })
            .child(
                div().size(px(46.)).child(
                    canvas(
                        |_, _, _| (),
                        move |bounds, _, window, _| {
                            let cx = f32::from(bounds.origin.x + bounds.size.width / 2.);
                            let cy = f32::from(bounds.origin.y + bounds.size.height / 2.);
                            let r = 18.0_f32;
                            let start_deg = 135.0_f32;
                            let sweep_deg = 270.0_f32;
                            let draw_arc = |window: &mut Window, end_f: f32, ink: gpui::Hsla| {
                                let steps = 24usize;
                                let count = ((steps as f32) * end_f).round().max(1.) as usize;
                                let mut path = PathBuilder::stroke(px(3.5));
                                for i in 0..=count {
                                    let t = (i as f32 / steps as f32).min(end_f);
                                    let rad = (start_deg + sweep_deg * t).to_radians();
                                    let pt = point(px(cx + r * rad.cos()), px(cy + r * rad.sin()));
                                    if i == 0 {
                                        path.move_to(pt);
                                    } else {
                                        path.line_to(pt);
                                    }
                                }
                                if let Ok(built) = path.build() {
                                    window.paint_path(built, ink);
                                }
                            };
                            draw_arc(window, 1.0, track_ink);
                            if frac > 0.005 {
                                draw_arc(window, frac, active_ink);
                            }
                            let angle = (start_deg + sweep_deg * frac).to_radians();
                            let mut needle = PathBuilder::stroke(px(2.));
                            needle.move_to(point(px(cx), px(cy)));
                            needle.line_to(point(
                                px(cx + (r - 4.) * angle.cos()),
                                px(cy + (r - 4.) * angle.sin()),
                            ));
                            if let Ok(built) = needle.build() {
                                window.paint_path(built, active_ink);
                            }
                        },
                    )
                    .size_full(),
                ),
            )
            .child(apply_text(div(), TextRole::Code).child(formatted))
            .child(apply_text(div(), TextRole::Meta).child(label)),
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parameter_steps_clamp_to_range() {
        assert_eq!(step_parameter(0.0, 0.5, (-12., 12.)), 0.5);
        assert_eq!(step_parameter(11.8, 1.0, (-12., 12.)), 12.0);
        assert_eq!(step_parameter(-11.8, -1.0, (-12., 12.)), -12.0);
    }
}
