//! Media timecode formatting and interactive playback scrubber.

use crate::{
    appearance::{Shape, Space, TextRole, apply_text, palette},
    primitives::{
        drawing::paint_rounded_rect,
        focus::focus_ring,
        input::{LinearTrack, TrackAxis, wheel_step},
    },
};
use gpui::{
    App, Bounds, Div, ElementId, KeyDownEvent, MouseButton, MouseDownEvent, MouseMoveEvent, Pixels,
    ScrollEvent, Stateful, Window, canvas, div, point, prelude::*, px, size,
};
use std::{cell::Cell, rc::Rc};

/// Format non-negative seconds as `MM:SS` or `HH:MM:SS`.
pub fn format_timecode(seconds: f64) -> String {
    let total = if seconds.is_finite() && seconds > 0. {
        seconds.floor() as u64
    } else {
        0
    };
    let h = total / 3600;
    let m = (total % 3600) / 60;
    let s = total % 60;
    if h > 0 {
        format!("{h:02}:{m:02}:{s:02}")
    } else {
        format!("{m:02}:{s:02}")
    }
}

/// Interactive media scrubber with buffered range, click/drag/wheel/keyboard seek, and timecode readout.
pub fn scrubber(
    id: impl Into<ElementId>,
    position: f64,
    duration: f64,
    buffered: Option<f64>,
    on_seek: impl Fn(f64, &mut Window, &mut App) + 'static,
) -> Stateful<Div> {
    let dur = if duration.is_finite() && duration > 0. {
        duration
    } else {
        1.
    };
    let pos = if position.is_finite() {
        position.clamp(0., dur)
    } else {
        0.
    };
    let frac = (pos / dur) as f32;
    let buf_frac = buffered
        .filter(|b| b.is_finite())
        .map(|b| (b.clamp(0., dur) / dur) as f32);

    let bounds_cell = Rc::new(Cell::new(Bounds::<Pixels>::default()));
    let b_paint = bounds_cell.clone();
    let b_down = bounds_cell.clone();
    let b_move = bounds_cell;
    let cb = Rc::new(on_seek);
    let cb_move = cb.clone();
    let cb_key = cb.clone();
    let cb_wheel = cb.clone();
    let p = palette();

    focus_ring(
        div()
            .id(id)
            .role(gpui::Role::Slider)
            .aria_label("Playback scrubber")
            .aria_value(format_timecode(pos))
            .tab_index(0)
            .w_full()
            .flex()
            .items_center()
            .gap(Space::SM)
            .on_key_down(move |ev: &KeyDownEvent, w, cx| {
                let step = if ev.keystroke.modifiers.shift {
                    15.
                } else {
                    5.
                };
                match ev.keystroke.key.as_str() {
                    "right" => {
                        cx.stop_propagation();
                        cb_key((pos + step).clamp(0., dur), w, cx);
                    }
                    "left" => {
                        cx.stop_propagation();
                        cb_key((pos - step).clamp(0., dur), w, cx);
                    }
                    _ => {}
                }
            })
            .on_scroll(move |ev: &ScrollEvent, w, cx| {
                let s = wheel_step(ev.delta, px(20.));
                if s != 0. {
                    cx.stop_propagation();
                    cb_wheel((pos + f64::from(s) * 2.).clamp(0., dur), w, cx);
                }
            })
            .child(apply_text(div(), TextRole::Code).child(format_timecode(pos)))
            .child(
                div()
                    .flex_1()
                    .h(px(24.))
                    .cursor_pointer()
                    .on_mouse_down(MouseButton::Left, move |ev: &MouseDownEvent, w, cx| {
                        let track = LinearTrack {
                            bounds: b_down.get(),
                            axis: TrackAxis::Horizontal,
                        };
                        cb(f64::from(track.fraction_at(ev.position)) * dur, w, cx);
                    })
                    .on_mouse_move(move |ev: &MouseMoveEvent, w, cx| {
                        if ev.pressed_button == Some(MouseButton::Left) {
                            let track = LinearTrack {
                                bounds: b_move.get(),
                                axis: TrackAxis::Horizontal,
                            };
                            cb_move(f64::from(track.fraction_at(ev.position)) * dur, w, cx);
                        }
                    })
                    .child(
                        canvas(
                            move |bounds, _, _| {
                                b_paint.set(bounds);
                                bounds
                            },
                            move |bounds, _, window, _| {
                                let y = bounds.origin.y + bounds.size.height / 2. - px(3.);
                                let track = Bounds {
                                    origin: point(bounds.origin.x, y),
                                    size: size(bounds.size.width, px(6.)),
                                };
                                paint_rounded_rect(window, track, Shape::full(), p.raised, None);
                                if let Some(bf) = buf_frac {
                                    paint_rounded_rect(
                                        window,
                                        Bounds {
                                            origin: point(bounds.origin.x, y),
                                            size: size(bounds.size.width * bf, px(6.)),
                                        },
                                        Shape::full(),
                                        p.border.opacity(0.6),
                                        None,
                                    );
                                }
                                let played_w = bounds.size.width * frac;
                                paint_rounded_rect(
                                    window,
                                    Bounds {
                                        origin: point(bounds.origin.x, y),
                                        size: size(played_w, px(6.)),
                                    },
                                    Shape::full(),
                                    p.accent,
                                    None,
                                );
                                let handle = Bounds {
                                    origin: point(
                                        bounds.origin.x + played_w - px(6.),
                                        bounds.origin.y + bounds.size.height / 2. - px(6.),
                                    ),
                                    size: size(px(12.), px(12.)),
                                };
                                paint_rounded_rect(
                                    window,
                                    handle,
                                    Shape::full(),
                                    p.body,
                                    Some(p.accent),
                                );
                            },
                        )
                        .size_full(),
                    ),
            )
            .child(apply_text(div(), TextRole::Meta).child(format_timecode(dur))),
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn formats_timecodes_cleanly() {
        assert_eq!(format_timecode(0.), "00:00");
        assert_eq!(format_timecode(65.), "01:05");
        assert_eq!(format_timecode(3661.), "01:01:01");
        assert_eq!(format_timecode(-5.), "00:00");
        assert_eq!(format_timecode(f64::NAN), "00:00");
    }
}
