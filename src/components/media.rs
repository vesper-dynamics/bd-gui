//! Production and media components: scrubbers, zoomable timelines, time rulers,
//! selection ranges, markers, track headers, waveforms, thumbnail strips, and
//! precision parameter controls.
//!
//! All components accept domain data and emit intent; decoding, playback, and
//! editing remain in their owning engines and applications.

use crate::{
    appearance::{
        BorderRole, ControlTone, InteractionState, Shape, Space, SurfaceRole, TextRole,
        apply_state, apply_surface, apply_text, border_style, color, palette,
    },
    components::{actions_ui::PresentationMode, monitoring::level_meter},
    primitives::{
        drawing::{graphic_image, paint_rounded_rect, paint_rule},
        focus::focus_ring,
        input::{LinearTrack, TrackAxis, wheel_step},
        layout::{cluster, spacer},
    },
};
use bd_theme::Role;
use gpui::{
    App, Bounds, Div, ElementId, KeyDownEvent, MouseButton, MouseDownEvent, MouseMoveEvent,
    ObjectFit, PathBuilder, Pixels, RenderImage, ScrollEvent, SharedString, Stateful, Window,
    canvas, div, point, prelude::*, px, size,
};
use std::{cell::Cell, rc::Rc, sync::Arc};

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
                    "right" => cb_key((pos + step).clamp(0., dur), w, cx),
                    "left" => cb_key((pos - step).clamp(0., dur), w, cx),
                    _ => {}
                }
            })
            .on_scroll(move |ev: &ScrollEvent, w, cx| {
                let s = wheel_step(ev.delta, px(20.));
                if s != 0. {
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
    /// Adjust zoom factor (e.g. from Ctrl+wheel or zoom controls).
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

/// Intents emitted by [`track_header`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TrackIntent {
    /// Toggle mute state.
    ToggleMute,
    /// Toggle solo state.
    ToggleSolo,
    /// Toggle record/edit arm state.
    ToggleArm,
}

/// Production track header with Mute/Solo/Arm toggles and inline level meter.
#[allow(clippy::too_many_arguments)]
pub fn track_header(
    id: impl Into<ElementId>,
    name: impl Into<SharedString>,
    armed: bool,
    muted: bool,
    solo: bool,
    level: f32,
    mode: PresentationMode,
    on_intent: impl Fn(TrackIntent, &mut Window, &mut App) + 'static,
) -> Stateful<Div> {
    let cb = Rc::new(on_intent);
    let flag = |label: &'static str, active: bool, role: Role, intent: TrackIntent| {
        let cb = cb.clone();
        focus_ring(
            apply_state(
                div(),
                if active && role == Role::Error {
                    ControlTone::Danger
                } else {
                    ControlTone::Ghost
                },
                if active {
                    InteractionState::selected()
                } else {
                    InteractionState::resting()
                },
            )
            .id((label, active as usize))
            .tab_index(0)
            .w(px(24.))
            .h(px(22.))
            .rounded(Shape::xs())
            .flex()
            .items_center()
            .justify_center()
            .on_click(move |_, w, cx| cb(intent, w, cx))
            .child(
                apply_text(div(), TextRole::Meta)
                    .text_color(color(if active { role } else { Role::Muted }))
                    .child(label),
            ),
        )
    };

    apply_surface(div().id(id), SurfaceRole::Raised)
        .px(Space::SM)
        .py(Space::XS)
        .rounded(Shape::md())
        .flex()
        .flex_col()
        .gap(Space::XS)
        .child(
            cluster(Space::XS)
                .child(
                    apply_text(div(), TextRole::Label)
                        .truncate()
                        .child(name.into()),
                )
                .child(spacer())
                .child(flag("M", muted, Role::Alert, TrackIntent::ToggleMute))
                .child(flag("S", solo, Role::Accent, TrackIntent::ToggleSolo))
                .child(flag("R", armed, Role::Error, TrackIntent::ToggleArm)),
        )
        .when(mode == PresentationMode::Detailed, |d| {
            d.child(level_meter(None, level, Some((level + 0.08).min(1.)), true))
        })
}

/// Symmetric audio waveform display with played progress and optional selection range highlight.
pub fn waveform_view(
    peaks: &[f32],
    progress: f32,
    selection: Option<(f32, f32)>,
    role: Role,
    height: f32,
) -> Div {
    let normalized: Vec<f32> = peaks
        .iter()
        .map(|&v| {
            if v.is_finite() {
                v.clamp(0.04, 1.)
            } else {
                0.04
            }
        })
        .collect();
    let prog = if progress.is_finite() {
        progress.clamp(0., 1.)
    } else {
        0.
    };
    let active_ink = color(role);
    let idle_ink = color(Role::Muted).opacity(0.45);
    let sel_bg = active_ink.opacity(0.18);
    let bg = palette().raised.opacity(0.45);

    div().w_full().h(px(height.max(28.))).child(
        canvas(
            |_, _, _| (),
            move |bounds, _, window, _| {
                paint_rounded_rect(window, bounds, Shape::sm(), bg, None);
                if let Some((a, b)) = selection {
                    let (lo, hi) = if a <= b { (a, b) } else { (b, a) };
                    let sx = bounds.origin.x + bounds.size.width * lo.clamp(0., 1.);
                    let sw = bounds.size.width * (hi.clamp(0., 1.) - lo.clamp(0., 1.));
                    paint_rounded_rect(
                        window,
                        Bounds {
                            origin: point(sx, bounds.origin.y),
                            size: size(sw, bounds.size.height),
                        },
                        Shape::xs(),
                        sel_bg,
                        None,
                    );
                }
                if normalized.is_empty() {
                    return;
                }
                let step = f32::from(bounds.size.width) / (normalized.len() as f32);
                let bar_w = (step * 0.65).clamp(1.5, 4.);
                let mid_y = bounds.origin.y + bounds.size.height / 2.;
                let max_half = f32::from(bounds.size.height) * 0.44;
                for (i, amp) in normalized.iter().enumerate() {
                    let frac = (i as f32 + 0.5) / (normalized.len() as f32);
                    let x = bounds.origin.x + px((i as f32) * step + (step - bar_w) / 2.);
                    let half = px(max_half * *amp);
                    let bar = Bounds {
                        origin: point(x, mid_y - half),
                        size: size(px(bar_w), half * 2.),
                    };
                    paint_rounded_rect(
                        window,
                        bar,
                        px(1.),
                        if frac <= prog { active_ink } else { idle_ink },
                        None,
                    );
                }
            },
        )
        .size_full(),
    )
}

/// Frame slot for [`thumbnail_strip`].
#[derive(Clone)]
pub struct ThumbnailSlot {
    /// Timecode or frame label.
    pub label: SharedString,
    /// Optional decoded frame image supplied by the host engine.
    pub image: Option<Arc<RenderImage>>,
}

/// Horizontal filmstrip of preview frames or timecode placeholders.
pub fn thumbnail_strip(
    id_prefix: &'static str,
    slots: &[ThumbnailSlot],
    active: Option<usize>,
    height: f32,
    on_select: impl Fn(usize, &mut Window, &mut App) + 'static,
) -> Div {
    let cb = Rc::new(on_select);
    let h = height.max(36.);
    let w = (h * 1.6).round();
    div()
        .flex()
        .items_center()
        .gap(Space::XXS)
        .overflow_hidden()
        .children(slots.iter().enumerate().map(|(idx, slot)| {
            let cb = cb.clone();
            let is_active = active == Some(idx);
            focus_ring(
                apply_surface(div().id((id_prefix, idx)), SurfaceRole::Raised)
                    .tab_index(0)
                    .cursor_pointer()
                    .w(px(w))
                    .h(px(h))
                    .rounded(Shape::xs())
                    .overflow_hidden()
                    .border_1()
                    .border_color(if is_active {
                        color(Role::Accent)
                    } else {
                        border_style(BorderRole::Hairline).color
                    })
                    .relative()
                    .on_click(move |_, w, cx| cb(idx, w, cx))
                    .when_some(slot.image.clone(), |d, img_data| {
                        d.child(graphic_image(img_data, ObjectFit::Cover).size_full())
                    })
                    .child(
                        div()
                            .absolute()
                            .bottom(px(2.))
                            .right(px(4.))
                            .px(px(4.))
                            .rounded(Shape::xs())
                            .bg(palette().canvas.opacity(0.78))
                            .child(apply_text(div(), TextRole::Meta).child(slot.label.clone())),
                    ),
            )
        }))
}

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
                    "up" | "right" => cb_key(step_parameter(val, step, (lo, hi)), w, cx),
                    "down" | "left" => cb_key(step_parameter(val, -step, (lo, hi)), w, cx),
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
    fn timecode_ruler_timeline_and_parameter_math_are_consistent() {
        assert_eq!(format_timecode(0.), "00:00");
        assert_eq!(format_timecode(65.), "01:05");
        assert_eq!(format_timecode(3661.), "01:01:01");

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

        assert_eq!(step_parameter(0.0, 0.5, (-12., 12.)), 0.5);
        assert_eq!(step_parameter(11.8, 1.0, (-12., 12.)), 12.0);
    }
}
