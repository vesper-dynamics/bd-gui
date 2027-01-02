//! Input controls: search bar, numeric stepper, checkboxes, radios, range sliders, and color pickers.

use crate::{
    appearance::{
        BorderRole, ControlTone, InteractionState, Shape, Space, SurfaceRole, TextRole,
        apply_state, apply_surface, apply_text, border_style, color, palette,
    },
    components::{
        icons::{Icon, icon_button},
        text_field::TextField,
    },
    primitives::{
        drawing::icon_glyph,
        focus::focus_ring,
        input::{LinearTrack, TrackAxis, wheel_step},
    },
};
use bd_theme::Role;
use gpui::{
    App, Bounds, Div, ElementId, Entity, Hsla, KeyDownEvent, MouseButton, MouseDownEvent,
    MouseMoveEvent, Pixels, ScrollEvent, SharedString, Stateful, Toggled, Window, canvas, div,
    prelude::*, px,
};
use std::{cell::Cell, rc::Rc};

/// Search input bar pairing a shared [`TextField`] with a magnifier glyph and contextual clear action.
pub fn search_bar(
    id: impl Into<ElementId>,
    field: Entity<TextField>,
    has_query: bool,
    on_clear: impl Fn(&mut Window, &mut App) + 'static,
) -> Stateful<Div> {
    apply_surface(div().id(id), SurfaceRole::Raised)
        .flex()
        .items_center()
        .gap(Space::XS)
        .px(Space::SM)
        .py(Space::XXS)
        .rounded(Shape::md())
        .child(icon_glyph(Icon::Search, px(15.), color(Role::Muted)))
        .child(div().flex_1().min_w(px(0.)).child(field))
        .when(has_query, |d| {
            d.child(
                icon_button("search-clear", Icon::Close, "Clear search", false)
                    .on_click(move |_, w, cx| on_clear(w, cx)),
            )
        })
}

/// Clamp and step a numeric value safely inside `min..=max`.
pub fn step_numeric(value: f64, delta: f64, min: f64, max: f64) -> f64 {
    if !min.is_finite() || !max.is_finite() {
        return 0.;
    }
    let (lo, hi) = if min <= max { (min, max) } else { (max, min) };
    let cur = if value.is_finite() { value } else { lo };
    let d = if delta.is_finite() { delta } else { 0. };
    (cur + d).clamp(lo, hi)
}

/// Compact numeric stepper supporting click, wheel, and ArrowUp/ArrowDown keyboard adjustment.
#[allow(clippy::too_many_arguments)]
pub fn numeric_input(
    id: impl Into<ElementId>,
    label: impl Into<SharedString>,
    value: f64,
    range: (f64, f64),
    step: f64,
    unit: &'static str,
    on_change: impl Fn(f64, &mut Window, &mut App) + 'static,
) -> Stateful<Div> {
    let label: SharedString = label.into();
    let step = if step.is_finite() && step > 0. {
        step
    } else {
        1.
    };
    let cb = Rc::new(on_change);
    let cb_dec = cb.clone();
    let cb_inc = cb.clone();
    let cb_key = cb.clone();
    let cb_wheel = cb;
    let (min, max) = range;
    let formatted = if unit.is_empty() {
        format!("{value:.0}")
    } else {
        format!("{value:.0} {unit}")
    };

    focus_ring(
        apply_surface(div().id(id), SurfaceRole::Raised)
            .role(gpui::Role::SpinButton)
            .aria_label(label)
            .aria_value(formatted.clone())
            .tab_index(0)
            .flex()
            .items_center()
            .gap(Space::XS)
            .px(Space::XS)
            .py(Space::XXS)
            .rounded(Shape::md())
            .on_key_down(
                move |event: &KeyDownEvent, w, cx| match event.keystroke.key.as_str() {
                    "up" | "right" => {
                        cx.stop_propagation();
                        let next = step_numeric(value, step, min, max);
                        if (next - value).abs() > f64::EPSILON {
                            cb_key(next, w, cx);
                        }
                    }
                    "down" | "left" => {
                        cx.stop_propagation();
                        let next = step_numeric(value, -step, min, max);
                        if (next - value).abs() > f64::EPSILON {
                            cb_key(next, w, cx);
                        }
                    }
                    _ => {}
                },
            )
            .on_scroll(move |event: &ScrollEvent, w, cx| {
                let s = wheel_step(event.delta, px(20.));
                if s != 0. {
                    cx.stop_propagation();
                    let dir = if s > 0. { step } else { -step };
                    let next = step_numeric(value, dir, min, max);
                    if (next - value).abs() > f64::EPSILON {
                        cb_wheel(next, w, cx);
                    }
                }
            })
            .child(
                apply_state(div(), ControlTone::Ghost, InteractionState::resting())
                    .id("num-dec")
                    .px(Space::XS)
                    .rounded(Shape::xs())
                    .on_click(move |_, w, cx| {
                        let next = step_numeric(value, -step, min, max);
                        if (next - value).abs() > f64::EPSILON {
                            cb_dec(next, w, cx);
                        }
                    })
                    .child("−"),
            )
            .child(
                apply_text(div(), TextRole::Code)
                    .min_w(px(52.))
                    .flex()
                    .justify_center()
                    .child(formatted),
            )
            .child(
                apply_state(div(), ControlTone::Ghost, InteractionState::resting())
                    .id("num-inc")
                    .px(Space::XS)
                    .rounded(Shape::xs())
                    .on_click(move |_, w, cx| {
                        let next = step_numeric(value, step, min, max);
                        if (next - value).abs() > f64::EPSILON {
                            cb_inc(next, w, cx);
                        }
                    })
                    .child("+"),
            ),
    )
}

/// Accessible checkbox row using shared appearance states and focus ring.
pub fn checkbox_row(
    id: impl Into<ElementId>,
    label: impl Into<SharedString>,
    checked: bool,
    on_toggle: impl Fn(bool, &mut Window, &mut App) + 'static,
) -> Stateful<Div> {
    let label: SharedString = label.into();
    focus_ring(
        div()
            .id(id)
            .role(gpui::Role::CheckBox)
            .aria_label(label.clone())
            .aria_toggled(if checked {
                Toggled::True
            } else {
                Toggled::False
            })
            .tab_index(0)
            .cursor_pointer()
            .flex()
            .items_center()
            .gap(Space::SM)
            .px(Space::SM)
            .py(Space::XS)
            .rounded(Shape::sm())
            .hover(|d| d.bg(color(Role::Hover)))
            .on_click(move |_, w, cx| on_toggle(!checked, w, cx))
            .child(
                div()
                    .size(px(16.))
                    .rounded(Shape::xs())
                    .border_1()
                    .border_color(color(if checked { Role::Accent } else { Role::Border }))
                    .bg(color(if checked { Role::Focus } else { Role::Raised }))
                    .flex()
                    .items_center()
                    .justify_center()
                    .when(checked, |d| {
                        d.child(icon_glyph(Icon::Check, px(12.), color(Role::Accent)))
                    }),
            )
            .child(apply_text(div(), TextRole::Label).child(label)),
    )
}

/// Accessible radio option control for mutually exclusive choices.
pub fn radio_option(
    id: impl Into<ElementId>,
    label: impl Into<SharedString>,
    selected: bool,
    on_select: impl Fn(&mut Window, &mut App) + 'static,
) -> Stateful<Div> {
    let label: SharedString = label.into();
    focus_ring(
        div()
            .id(id)
            .role(gpui::Role::RadioButton)
            .aria_label(label.clone())
            .aria_selected(selected)
            .tab_index(0)
            .cursor_pointer()
            .flex()
            .items_center()
            .gap(Space::SM)
            .px(Space::SM)
            .py(Space::XS)
            .rounded(Shape::sm())
            .hover(|d| d.bg(color(Role::Hover)))
            .on_click(move |_, w, cx| on_select(w, cx))
            .child(
                div()
                    .size(px(16.))
                    .rounded(Shape::full())
                    .border_1()
                    .border_color(color(if selected { Role::Accent } else { Role::Border }))
                    .bg(color(if selected { Role::Focus } else { Role::Raised }))
                    .flex()
                    .items_center()
                    .justify_center()
                    .when(selected, |d| {
                        d.child(
                            div()
                                .size(px(8.))
                                .rounded(Shape::full())
                                .bg(color(Role::Accent)),
                        )
                    }),
            )
            .child(apply_text(div(), TextRole::Label).child(label)),
    )
}

/// Clamp and order a normalized range `(start, end)` within `0.0..=1.0`.
pub fn clamp_range(start: f32, end: f32) -> (f32, f32) {
    let a = if start.is_finite() {
        start.clamp(0., 1.)
    } else {
        0.
    };
    let b = if end.is_finite() {
        end.clamp(0., 1.)
    } else {
        1.
    };
    if a <= b { (a, b) } else { (b, a) }
}

/// Update whichever handle of `(start, end)` is closer to `fraction`.
pub fn update_closest_handle(start: f32, end: f32, fraction: f32) -> (f32, f32) {
    let (s, e) = clamp_range(start, end);
    let f = if fraction.is_finite() {
        fraction.clamp(0., 1.)
    } else {
        s
    };
    if (f - s).abs() <= (f - e).abs() {
        clamp_range(f, e)
    } else {
        clamp_range(s, f)
    }
}

/// Shift a normalized range `(start, end)` by `delta` while preserving its span.
pub fn shift_range(start: f32, end: f32, delta: f32) -> (f32, f32) {
    let (s, e) = clamp_range(start, end);
    if !delta.is_finite() || delta == 0. {
        return (s, e);
    }
    let span = (e - s).clamp(0., 1.);
    let ns = (s + delta).clamp(0., (1. - span).max(0.));
    (ns, (ns + span).min(1.))
}

/// Dual-handle normalized range slider (`0.0..=1.0`) supporting click, drag, mouse wheel, and keyboard arrows.
pub fn range_slider(
    id: impl Into<ElementId>,
    label: impl Into<SharedString>,
    start: f32,
    end: f32,
    on_change: impl Fn(f32, f32, &mut Window, &mut App) + 'static,
) -> Stateful<Div> {
    let (s, e) = clamp_range(start, end);
    let bounds_cell = Rc::new(Cell::new(Bounds::<Pixels>::default()));
    let bounds_paint = bounds_cell.clone();
    let bounds_down = bounds_cell.clone();
    let bounds_move = bounds_cell;
    let cb = Rc::new(on_change);
    let cb_move = cb.clone();
    let cb_wheel = cb.clone();
    let cb_key = cb.clone();
    let p = palette();

    focus_ring(
        div()
            .id(id)
            .role(gpui::Role::Slider)
            .aria_label(label.into())
            .tab_index(0)
            .w_full()
            .h(px(28.))
            .flex()
            .items_center()
            .cursor_pointer()
            .on_mouse_down(MouseButton::Left, move |ev: &MouseDownEvent, w, cx| {
                let track = LinearTrack {
                    bounds: bounds_down.get(),
                    axis: TrackAxis::Horizontal,
                };
                let (ns, ne) = update_closest_handle(s, e, track.fraction_at(ev.position));
                cb(ns, ne, w, cx);
            })
            .on_mouse_move(move |ev: &MouseMoveEvent, w, cx| {
                if ev.pressed_button == Some(MouseButton::Left) {
                    let track = LinearTrack {
                        bounds: bounds_move.get(),
                        axis: TrackAxis::Horizontal,
                    };
                    let (ns, ne) = update_closest_handle(s, e, track.fraction_at(ev.position));
                    cb_move(ns, ne, w, cx);
                }
            })
            .on_scroll(move |ev: &ScrollEvent, w, cx| {
                let step = wheel_step(ev.delta, px(24.));
                if step != 0. {
                    cx.stop_propagation();
                    let delta = step.signum() * 0.04;
                    let (ns, ne) = if ev.modifiers.shift {
                        clamp_range(s, (e + delta).clamp(0., 1.))
                    } else {
                        shift_range(s, e, delta)
                    };
                    if (ns - s).abs() > f32::EPSILON || (ne - e).abs() > f32::EPSILON {
                        cb_wheel(ns, ne, w, cx);
                    }
                }
            })
            .on_key_down(move |ev: &KeyDownEvent, w, cx| {
                let delta = match ev.keystroke.key.as_str() {
                    "left" | "down" => -0.04,
                    "right" | "up" => 0.04,
                    _ => return,
                };
                cx.stop_propagation();
                let (ns, ne) = if ev.keystroke.modifiers.shift {
                    clamp_range(s, (e + delta).clamp(0., 1.))
                } else {
                    shift_range(s, e, delta)
                };
                if (ns - s).abs() > f32::EPSILON || (ne - e).abs() > f32::EPSILON {
                    cb_key(ns, ne, w, cx);
                }
            })
            .child(
                canvas(
                    move |bounds, _, _| {
                        bounds_paint.set(bounds);
                        bounds
                    },
                    move |bounds, _, window, _| {
                        let track_y = bounds.origin.y + bounds.size.height / 2. - px(3.);
                        let track_bounds = Bounds {
                            origin: gpui::point(bounds.origin.x, track_y),
                            size: gpui::size(bounds.size.width, px(6.)),
                        };
                        crate::primitives::drawing::paint_rounded_rect(
                            window,
                            track_bounds,
                            Shape::full(),
                            p.raised,
                            Some(border_style(BorderRole::Hairline).color),
                        );
                        let sx = bounds.origin.x + bounds.size.width * s;
                        let ex = bounds.origin.x + bounds.size.width * e;
                        let fill_bounds = Bounds {
                            origin: gpui::point(sx, track_y),
                            size: gpui::size((ex - sx).max(px(4.)), px(6.)),
                        };
                        crate::primitives::drawing::paint_rounded_rect(
                            window,
                            fill_bounds,
                            Shape::full(),
                            p.accent,
                            None,
                        );
                        for hx in [sx, ex] {
                            let thumb = Bounds {
                                origin: gpui::point(hx - px(6.), bounds.origin.y + px(8.)),
                                size: gpui::size(px(12.), px(12.)),
                            };
                            crate::primitives::drawing::paint_rounded_rect(
                                window,
                                thumb,
                                Shape::full(),
                                p.body,
                                Some(p.accent),
                            );
                        }
                    },
                )
                .w_full()
                .h_full(),
            ),
    )
}

/// Named color swatch for [`color_picker`].
#[derive(Debug, Clone, Copy)]
pub struct ColorSwatch {
    /// Accessible color name.
    pub name: &'static str,
    /// Resolved swatch color.
    pub color: Hsla,
}

/// Accessible palette swatch picker with clear selected and focus rings.
pub fn color_picker(
    id_prefix: &'static str,
    swatches: &[ColorSwatch],
    selected: usize,
    on_select: impl Fn(usize, &mut Window, &mut App) + 'static,
) -> Div {
    let cb = Rc::new(on_select);
    div()
        .flex()
        .flex_wrap()
        .items_center()
        .gap(Space::XS)
        .children(swatches.iter().enumerate().map(|(index, swatch)| {
            let cb = cb.clone();
            let active = index == selected;
            focus_ring(
                div()
                    .id((id_prefix, index))
                    .role(gpui::Role::RadioButton)
                    .aria_label(swatch.name)
                    .aria_selected(active)
                    .tab_index(0)
                    .cursor_pointer()
                    .size(px(26.))
                    .rounded(Shape::full())
                    .p(px(2.))
                    .border_2()
                    .border_color(if active {
                        color(Role::Accent)
                    } else {
                        border_style(BorderRole::Hairline).color
                    })
                    .on_click(move |_, w, cx| cb(index, w, cx))
                    .child(div().size_full().rounded(Shape::full()).bg(swatch.color)),
            )
        }))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn numeric_and_range_helpers_clamp_safely() {
        assert_eq!(step_numeric(10., 5., 0., 12.), 12.);
        assert_eq!(step_numeric(2., -5., 0., 12.), 0.);
        assert_eq!(step_numeric(f64::NAN, 1., 0., 10.), 1.);

        assert_eq!(clamp_range(0.8, 0.2), (0.2, 0.8));
        assert_eq!(clamp_range(-0.5, 1.5), (0.0, 1.0));
        assert_eq!(update_closest_handle(0.2, 0.8, 0.3), (0.3, 0.8));
        assert_eq!(update_closest_handle(0.2, 0.8, 0.7), (0.2, 0.7));
        let (s, e) = shift_range(0.2, 0.5, 0.1);
        assert!((s - 0.3).abs() < 1e-5 && (e - 0.6).abs() < 1e-5);
        assert_eq!(shift_range(0.8, 1.0, 0.2), (0.8, 1.0));
        assert_eq!(shift_range(0.0, 0.3, -0.2), (0.0, 0.3));
    }
}
