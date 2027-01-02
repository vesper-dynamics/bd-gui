//! Zoomable time ruler, timeline viewport math, selection ranges, and markers.

use super::scrubber::format_timecode;
use crate::{
    appearance::{
        BorderRole, Shape, Space, SurfaceRole, TextRole, apply_surface, apply_text, border_style,
        color, palette,
    },
    primitives::{
        drawing::{paint_rounded_rect, paint_rule},
        input::{LinearTrack, TrackAxis, wheel_step},
    },
};
use bd_theme::Role;
use gpui::{
    App, Bounds, Div, ElementId, MouseButton, MouseDownEvent, MouseMoveEvent, Pixels, ScrollEvent,
    SharedString, Stateful, Window, canvas, div, point, prelude::*, px, size,
};
use std::{cell::Cell, rc::Rc};

/// One tick mark produced by [`ruler_ticks`].
#[derive(Debug, Clone, PartialEq)]
pub struct RulerTick {
    /// Timestamp in seconds.
    pub seconds: f64,
    /// Horizontal fraction across the visible ruler (`0.0..=1.0`).
    pub fraction: f32,
    /// Whether this is a major labelled tick.
    pub major: bool,
}

/// Compute adaptive major/minor tick intervals for a visible time span and logical width.
pub fn ruler_ticks(start_sec: f64, visible_sec: f64, width_px: f32) -> Vec<RulerTick> {
    if !start_sec.is_finite()
        || !visible_sec.is_finite()
        || visible_sec <= 0.
        || !width_px.is_finite()
        || width_px <= 0.
    {
        return Vec::new();
    }
    let steps = [0.5, 1., 2., 5., 10., 15., 30., 60., 120., 300., 600.];
    let target_major = (visible_sec / ((width_px / 96.).max(1.) as f64)).max(0.5);
    let major_step = steps
        .iter()
        .copied()
        .find(|&s| s >= target_major)
        .unwrap_or(600.);
    let minor_step = major_step / 2.;
    let first = (start_sec / minor_step).ceil() * minor_step;
    let end = start_sec + visible_sec;
    let mut ticks = Vec::new();
    let mut t = first;
    while t <= end + 1e-6 && ticks.len() < 128 {
        let frac = ((t - start_sec) / visible_sec).clamp(0., 1.) as f32;
        let major = ((t / major_step) - (t / major_step).round()).abs() < 1e-3;
        ticks.push(RulerTick {
            seconds: t,
            fraction: frac,
            major,
        });
        t += minor_step;
    }
    ticks
}

/// Time ruler displaying adaptive major/minor ticks and formatted timecode labels.
pub fn time_ruler(start_sec: f64, visible_sec: f64, width_px: f32) -> Div {
    let ticks = ruler_ticks(start_sec, visible_sec, width_px);
    let tick_ink = border_style(BorderRole::Subtle).color;
    let paint_ticks = ticks.clone();

    div()
        .relative()
        .w_full()
        .h(px(24.))
        .border_b_1()
        .border_color(border_style(BorderRole::Hairline).color)
        .overflow_hidden()
        .child(
            canvas(
                |_, _, _| (),
                move |bounds, _, window, _| {
                    for tick in &paint_ticks {
                        let x = bounds.origin.x + bounds.size.width * tick.fraction;
                        let h = if tick.major { px(10.) } else { px(5.) };
                        paint_rule(
                            window,
                            point(x, bounds.bottom() - h),
                            h,
                            false,
                            px(1.),
                            tick_ink,
                        );
                    }
                },
            )
            .size_full(),
        )
        .children(ticks.into_iter().filter(|t| t.major).map(|t| {
            div()
                .absolute()
                .top(px(2.))
                .left(gpui::relative(t.fraction))
                .pl(px(3.))
                .child(apply_text(div(), TextRole::Meta).child(format_timecode(t.seconds)))
        }))
}

/// Named marker placed on a [`timeline`].
#[derive(Debug, Clone)]
pub struct TimelineMarker {
    /// Marker timestamp in seconds.
    pub seconds: f64,
    /// Short marker label.
    pub label: SharedString,
    /// Semantic color role for the marker flag.
    pub role: Role,
}

/// Viewport state for a zoomable [`timeline`].
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct TimelineView {
    /// Total media duration in seconds.
    pub duration: f64,
    /// Current playhead timestamp in seconds.
    pub playhead: f64,
    /// Leftmost visible timestamp in seconds.
    pub view_start: f64,
    /// Zoom factor (`1.0` = full duration visible; higher = zoomed in).
    pub zoom: f64,
}

impl TimelineView {
    /// Visible duration in seconds at the current zoom factor.
    pub fn visible_span(&self) -> f64 {
        let dur = self.duration.max(0.1);
        let z = if self.zoom.is_finite() {
            self.zoom.clamp(1., 64.)
        } else {
            1.
        };
        dur / z
    }

    /// Map a timestamp in seconds to a normalized fraction in the visible viewport (`0.0..=1.0`).
    pub fn time_to_fraction(&self, seconds: f64) -> Option<f32> {
        let span = self.visible_span();
        let rel = (seconds - self.view_start) / span;
        if (-0.01..=1.01).contains(&rel) {
            Some(rel.clamp(0., 1.) as f32)
        } else {
            None
        }
    }

    /// Map a normalized visible fraction (`0.0..=1.0`) back to seconds.
    pub fn fraction_to_time(&self, fraction: f32) -> f64 {
        let f = if fraction.is_finite() {
            fraction.clamp(0., 1.)
        } else {
            0.
        };
        (self.view_start + f64::from(f) * self.visible_span()).clamp(0., self.duration.max(0.))
    }
}

/// Intents emitted by [`timeline`].
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum TimelineIntent {
    /// Move the playhead to `seconds`.
    Seek(f64),
    /// Adjust zoom factor (e.g. from wheel or zoom controls).
    Zoom(f64),
    /// Select a named marker by index.
    SelectMarker(usize),
}

/// Zoomable timeline combining a [`time_ruler`], selection range, playhead, and named markers.
pub fn timeline(
    id: impl Into<ElementId>,
    view: TimelineView,
    markers: &[TimelineMarker],
    selection: Option<(f64, f64)>,
    on_intent: impl Fn(TimelineIntent, &mut Window, &mut App) + 'static,
) -> Stateful<Div> {
    let cb = Rc::new(on_intent);
    let cb_down = cb.clone();
    let cb_move = cb.clone();
    let cb_wheel = cb.clone();
    let bounds_cell = Rc::new(Cell::new(Bounds::<Pixels>::default()));
    let b_paint = bounds_cell.clone();
    let b_down = bounds_cell.clone();
    let b_move = bounds_cell;
    let p = palette();

    let sel_fracs = selection.map(|(a, b)| {
        let (lo, hi) = if a <= b { (a, b) } else { (b, a) };
        let span = view.visible_span();
        (
            ((lo - view.view_start) / span).clamp(0., 1.) as f32,
            ((hi - view.view_start) / span).clamp(0., 1.) as f32,
        )
    });
    let playhead_frac = view.time_to_fraction(view.playhead);

    apply_surface(div().id(id), SurfaceRole::Content)
        .rounded(Shape::md())
        .overflow_hidden()
        .flex()
        .flex_col()
        .on_scroll(move |ev: &ScrollEvent, w, cx| {
            let s = wheel_step(ev.delta, px(20.));
            if s != 0. {
                cx.stop_propagation();
                let factor = if s > 0. { 1.15 } else { 1. / 1.15 };
                cb_wheel(
                    TimelineIntent::Zoom((view.zoom * factor).clamp(1., 64.)),
                    w,
                    cx,
                );
            }
        })
        .child(time_ruler(view.view_start, view.visible_span(), 640.))
        .child(
            div()
                .relative()
                .w_full()
                .h(px(44.))
                .cursor_pointer()
                .on_mouse_down(MouseButton::Left, move |ev: &MouseDownEvent, w, cx| {
                    let track = LinearTrack {
                        bounds: b_down.get(),
                        axis: TrackAxis::Horizontal,
                    };
                    cb_down(
                        TimelineIntent::Seek(view.fraction_to_time(track.fraction_at(ev.position))),
                        w,
                        cx,
                    );
                })
                .on_mouse_move(move |ev: &MouseMoveEvent, w, cx| {
                    if ev.pressed_button == Some(MouseButton::Left) {
                        let track = LinearTrack {
                            bounds: b_move.get(),
                            axis: TrackAxis::Horizontal,
                        };
                        cb_move(
                            TimelineIntent::Seek(
                                view.fraction_to_time(track.fraction_at(ev.position)),
                            ),
                            w,
                            cx,
                        );
                    }
                })
                .child(
                    canvas(
                        move |bounds, _, _| {
                            b_paint.set(bounds);
                            bounds
                        },
                        move |bounds, _, window, _| {
                            if let Some((sf, ef)) = sel_fracs
                                && ef > sf
                            {
                                let sx = bounds.origin.x + bounds.size.width * sf;
                                let sw = bounds.size.width * (ef - sf);
                                paint_rounded_rect(
                                    window,
                                    Bounds {
                                        origin: point(sx, bounds.origin.y + px(2.)),
                                        size: size(sw, bounds.size.height - px(4.)),
                                    },
                                    Shape::xs(),
                                    p.accent.opacity(0.22),
                                    Some(p.accent.opacity(0.65)),
                                );
                            }
                            if let Some(pf) = playhead_frac {
                                let x = bounds.origin.x + bounds.size.width * pf;
                                paint_rule(
                                    window,
                                    point(x, bounds.origin.y),
                                    bounds.size.height,
                                    false,
                                    px(2.),
                                    p.accent,
                                );
                            }
                        },
                    )
                    .size_full(),
                )
                .children(markers.iter().enumerate().filter_map(|(idx, marker)| {
                    let f = view.time_to_fraction(marker.seconds)?;
                    let cb = cb.clone();
                    Some(
                        div()
                            .id(("timeline-marker", idx))
                            .absolute()
                            .top(px(4.))
                            .left(gpui::relative(f))
                            .px(Space::XS)
                            .py(px(1.))
                            .rounded(Shape::xs())
                            .bg(color(marker.role).opacity(0.22))
                            .border_1()
                            .border_color(color(marker.role))
                            .cursor_pointer()
                            .on_click(move |_, w, cx| {
                                cx.stop_propagation();
                                cb(TimelineIntent::SelectMarker(idx), w, cx);
                            })
                            .child(
                                apply_text(div(), TextRole::Meta)
                                    .text_color(color(marker.role))
                                    .child(marker.label.clone()),
                            ),
                    )
                })),
        )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ruler_and_timeline_viewport_stay_bounded() {
        let ticks = ruler_ticks(0., 60., 600.);
        assert!(!ticks.is_empty());
        assert!(ticks.iter().any(|t| t.major));

        let view = TimelineView {
            duration: 120.,
            playhead: 30.,
            view_start: 10.,
            zoom: 2.,
        };
        assert!((view.visible_span() - 60.).abs() < 1e-6);
        assert!((view.fraction_to_time(0.5) - 40.).abs() < 1e-6);
        assert!((view.time_to_fraction(40.).unwrap() - 0.5).abs() < 1e-4);
        assert_eq!(view.time_to_fraction(95.), None);
    }
}
