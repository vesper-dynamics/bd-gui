//! Monitoring and telemetry components: line/area graphs, sparklines, gauges,
//! bar charts, level meters, and live-updating metric cards.

use crate::{
    appearance::{
        BorderRole, Shape, Space, SurfaceRole, TextRole, apply_surface, apply_text, border_style,
        color, palette,
    },
    components::actions_ui::PresentationMode,
    primitives::{
        drawing::{paint_rounded_rect, paint_rule},
        layout::{col, row, spacer},
    },
};
use bd_theme::Role;
use gpui::{Bounds, Div, PathBuilder, SharedString, canvas, div, point, prelude::*, px, size};

/// Normalize `value` inside `(min, max)` to `0.0..=1.0`, safely handling NaN or degenerate ranges.
fn normalize_sample(value: f64, min: f64, max: f64) -> f32 {
    if !value.is_finite() || !min.is_finite() || !max.is_finite() || max <= min {
        return 0.;
    }
    ((value - min) / (max - min)).clamp(0., 1.) as f32
}

/// Downsample a normalized time series to at most `max_points` using min/max
/// bucket envelopes so peaks, troughs, and `None` gaps survive at any width.
fn downsample_series(samples: &[Option<f32>], max_points: usize) -> Vec<Option<f32>> {
    if samples.len() <= max_points || max_points < 2 {
        return samples.to_vec();
    }
    let buckets = (max_points / 2).max(1);
    let len = samples.len();
    let mut out = Vec::with_capacity(buckets * 2);
    for b in 0..buckets {
        let start = (b * len) / buckets;
        let end = (((b + 1) * len) / buckets).max(start + 1).min(len);
        let mut min_entry: Option<(usize, f32)> = None;
        let mut max_entry: Option<(usize, f32)> = None;
        for (offset, item) in samples[start..end].iter().enumerate() {
            if let Some(v) = *item {
                if min_entry.is_none_or(|(_, m)| v < m) {
                    min_entry = Some((offset, v));
                }
                if max_entry.is_none_or(|(_, m)| v > m) {
                    max_entry = Some((offset, v));
                }
            }
        }
        match (min_entry, max_entry) {
            (None, _) | (_, None) => out.push(None),
            (Some((mi, mv)), Some((xi, xv))) => {
                if mi == xi {
                    out.push(Some(mv));
                } else if mi < xi {
                    out.push(Some(mv));
                    out.push(Some(xv));
                } else {
                    out.push(Some(xv));
                    out.push(Some(mv));
                }
            }
        }
    }
    out
}

/// Time-series line or filled area graph supporting `None` gaps and subtle grid rules.
/// Automatically downsamples dense inputs to match rendered pixel width.
pub fn line_graph(
    samples: &[Option<f64>],
    range: (f64, f64),
    role: Role,
    filled_area: bool,
    height: f32,
) -> Div {
    let raw_pts: Vec<Option<f32>> = samples
        .iter()
        .map(|s| s.map(|v| normalize_sample(v, range.0, range.1)))
        .collect();
    let pre_capped = downsample_series(&raw_pts, 2048);
    let stroke_color = color(role);
    let fill_color = stroke_color.opacity(0.18);
    let grid_color = border_style(BorderRole::Hairline).color;
    let bg = palette().raised.opacity(0.5);

    div().w_full().h(px(height.max(24.))).child(
        canvas(
            |_, _, _| (),
            move |bounds, _, window, _| {
                paint_rounded_rect(window, bounds, Shape::sm(), bg, Some(grid_color));
                for ratio in [0.25_f32, 0.5, 0.75] {
                    paint_rule(
                        window,
                        point(
                            bounds.origin.x,
                            bounds.origin.y + bounds.size.height * ratio,
                        ),
                        bounds.size.width,
                        true,
                        px(1.),
                        grid_color,
                    );
                }
                let max_pts =
                    ((f32::from(bounds.size.width) * 1.5).round() as usize).clamp(32, 1024);
                let pts = downsample_series(&pre_capped, max_pts);
                let count = pts.len();
                if count < 2 {
                    return;
                }
                let denom = (count - 1) as f32;
                let mut seg_start: Option<gpui::Pixels> = None;
                let mut prev: Option<gpui::Point<gpui::Pixels>> = None;
                let mut area = PathBuilder::fill();
                for (i, val) in pts.iter().enumerate() {
                    let Some(v) = val else {
                        if filled_area && let (Some(start_x), Some(last)) = (seg_start, prev) {
                            area.line_to(point(last.x, bounds.bottom()));
                            area.line_to(point(start_x, bounds.bottom()));
                            area.close();
                        }
                        seg_start = None;
                        prev = None;
                        continue;
                    };
                    let x = bounds.origin.x + bounds.size.width * (i as f32 / denom);
                    let y = bounds.origin.y + bounds.size.height * (1.0 - *v);
                    let cur = point(x, y);
                    if let Some(last) = prev {
                        let mut stroke =
                            PathBuilder::stroke(px(if height < 44. { 1.5 } else { 2. }));
                        stroke.move_to(last);
                        stroke.line_to(cur);
                        if let Ok(built) = stroke.build() {
                            window.paint_path(built, stroke_color);
                        }
                        if filled_area {
                            area.line_to(cur);
                        }
                    } else if filled_area {
                        seg_start = Some(cur.x);
                        area.move_to(cur);
                    }
                    prev = Some(cur);
                }
                if filled_area && let (Some(start_x), Some(last)) = (seg_start, prev) {
                    area.line_to(point(last.x, bounds.bottom()));
                    area.line_to(point(start_x, bounds.bottom()));
                    area.close();
                    if let Ok(built) = area.build() {
                        window.paint_path(built, fill_color);
                    }
                }
            },
        )
        .w_full()
        .h_full(),
    )
}

/// Compact inline sparkline for cards, tables, and headers.
/// Automatically downsamples dense inputs to match rendered pixel width.
pub fn sparkline(samples: &[f64], role: Role, width: f32, height: f32) -> Div {
    let min = samples
        .iter()
        .copied()
        .filter(|v| v.is_finite())
        .fold(f64::INFINITY, f64::min);
    let max = samples
        .iter()
        .copied()
        .filter(|v| v.is_finite())
        .fold(f64::NEG_INFINITY, f64::max);
    let span = if min.is_finite() && max.is_finite() && max > min {
        (min, max)
    } else {
        (0., 1.)
    };
    let raw_pts: Vec<Option<f32>> = samples
        .iter()
        .map(|&v| Some(normalize_sample(v, span.0, span.1)))
        .collect();
    let max_pts = ((width.max(24.) * 1.5).round() as usize).clamp(16, 256);
    let pts: Vec<f32> = downsample_series(&raw_pts, max_pts)
        .into_iter()
        .flatten()
        .collect();
    let ink = color(role);

    div().w(px(width.max(24.))).h(px(height.max(14.))).child(
        canvas(
            |_, _, _| (),
            move |bounds, _, window, _| {
                if pts.len() < 2 {
                    return;
                }
                let denom = (pts.len() - 1) as f32;
                let mut prev = None;
                for (i, v) in pts.iter().enumerate() {
                    let x = bounds.origin.x + bounds.size.width * (i as f32 / denom);
                    let y = bounds.origin.y + px(2.) + (bounds.size.height - px(4.)) * (1. - *v);
                    let cur = point(x, y);
                    if let Some(last) = prev {
                        let mut stroke = PathBuilder::stroke(px(1.5));
                        stroke.move_to(last);
                        stroke.line_to(cur);
                        if let Ok(built) = stroke.build() {
                            window.paint_path(built, ink);
                        }
                    }
                    prev = Some(cur);
                }
            },
        )
        .w_full()
        .h_full(),
    )
}

/// Radial arc gauge with centered numeric readout and label.
pub fn radial_gauge(
    label: impl Into<SharedString>,
    value_text: impl Into<SharedString>,
    fraction: f32,
    role: Role,
    size_px: f32,
) -> Div {
    let frac = if fraction.is_finite() {
        fraction.clamp(0., 1.)
    } else {
        0.
    };
    let track_ink = color(Role::Border).opacity(0.45);
    let fill_ink = color(role);
    let dim = size_px.max(56.);

    col()
        .gap(Space::XS)
        .items_center()
        .child(
            div()
                .relative()
                .size(px(dim))
                .child(
                    canvas(
                        |_, _, _| (),
                        move |bounds, _, window, _| {
                            let cx = f32::from(bounds.origin.x + bounds.size.width / 2.);
                            let cy = f32::from(bounds.origin.y + bounds.size.height / 2.);
                            let r = (f32::from(bounds.size.width.min(bounds.size.height)) / 2.
                                - 6.)
                                .max(8.);
                            let start_deg = 135.0_f32;
                            let sweep_deg = 270.0_f32;
                            let paint_arc =
                                |window: &mut gpui::Window, end_frac: f32, ink: gpui::Hsla| {
                                    let steps = 28usize;
                                    let count =
                                        ((steps as f32) * end_frac).round().max(1.) as usize;
                                    let mut path = PathBuilder::stroke(px(5.));
                                    for i in 0..=count {
                                        let t = (i as f32 / steps as f32).min(end_frac);
                                        let rad = (start_deg + sweep_deg * t).to_radians();
                                        let pt =
                                            point(px(cx + r * rad.cos()), px(cy + r * rad.sin()));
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
                            paint_arc(window, 1.0, track_ink);
                            if frac > 0.005 {
                                paint_arc(window, frac, fill_ink);
                            }
                        },
                    )
                    .size_full(),
                )
                .child(
                    div()
                        .absolute()
                        .inset_0()
                        .flex()
                        .items_center()
                        .justify_center()
                        .child(
                            apply_text(div(), TextRole::Label)
                                .text_color(fill_ink)
                                .child(value_text.into()),
                        ),
                ),
        )
        .child(apply_text(div(), TextRole::Meta).child(label.into()))
}

/// Linear bar gauge pairing label, numeric value, and semantic fill bar.
pub fn bar_gauge(
    label: impl Into<SharedString>,
    value_text: impl Into<SharedString>,
    fraction: f32,
    role: Role,
) -> Div {
    let frac = if fraction.is_finite() {
        fraction.clamp(0., 1.)
    } else {
        0.
    };
    col()
        .gap(Space::XXS)
        .w_full()
        .child(
            row()
                .gap(Space::SM)
                .child(apply_text(div(), TextRole::Meta).child(label.into()))
                .child(spacer())
                .child(
                    apply_text(div(), TextRole::Code)
                        .text_color(color(role))
                        .child(value_text.into()),
                ),
        )
        .child(
            div()
                .w_full()
                .h(px(7.))
                .rounded(Shape::full())
                .bg(palette().raised)
                .overflow_hidden()
                .child(
                    div()
                        .h_full()
                        .w(gpui::relative(frac))
                        .rounded(Shape::full())
                        .bg(color(role)),
                ),
        )
}

/// Single vertical bar entry for [`bar_chart`].
#[derive(Debug, Clone)]
pub struct BarDatum {
    /// Category label.
    pub label: SharedString,
    /// Normalized height (`0.0..=1.0`).
    pub fraction: f32,
    /// Semantic color role for this bar.
    pub role: Role,
}

/// Vertical comparison bar chart with semantic roles and bottom labels.
pub fn bar_chart(bars: &[BarDatum], height: f32) -> Div {
    let bar_area_h = (height - 22.).max(32.);
    div()
        .w_full()
        .flex()
        .items_end()
        .gap(Space::SM)
        .children(bars.iter().map(|bar| {
            let f = if bar.fraction.is_finite() {
                bar.fraction.clamp(0., 1.)
            } else {
                0.
            };
            col()
                .gap(Space::XXS)
                .flex_1()
                .items_center()
                .child(
                    div()
                        .w_full()
                        .h(px(bar_area_h))
                        .flex()
                        .items_end()
                        .justify_center()
                        .rounded(Shape::xs())
                        .bg(palette().raised.opacity(0.45))
                        .overflow_hidden()
                        .child(
                            div()
                                .w_full()
                                .h(px((bar_area_h * f).max(2.)))
                                .rounded_t(Shape::xs())
                                .bg(color(bar.role)),
                        ),
                )
                .child(apply_text(div(), TextRole::Meta).child(bar.label.clone()))
        }))
}

/// Level meter with green/amber/red semantic zones and optional peak-hold marker.
pub fn level_meter(
    label: Option<SharedString>,
    level: f32,
    peak: Option<f32>,
    horizontal: bool,
) -> Div {
    let lvl = if level.is_finite() {
        level.clamp(0., 1.)
    } else {
        0.
    };
    let pk = peak.and_then(|v| v.is_finite().then_some(v.clamp(0., 1.)));
    let zone_role = if lvl >= 0.88 {
        Role::Error
    } else if lvl >= 0.68 {
        Role::Alert
    } else {
        Role::Success
    };
    let fill_ink = color(zone_role);
    let peak_ink = color(Role::Body);
    let track_bg = palette().raised;

    let meter = div()
        .when(horizontal, |d| d.w_full().h(px(8.)))
        .when(!horizontal, |d| d.w(px(10.)).h(px(72.)))
        .child(
            canvas(
                |_, _, _| (),
                move |bounds, _, window, _| {
                    paint_rounded_rect(window, bounds, Shape::full(), track_bg, None);
                    let filled = if horizontal {
                        Bounds {
                            origin: bounds.origin,
                            size: size(bounds.size.width * lvl, bounds.size.height),
                        }
                    } else {
                        let h = bounds.size.height * lvl;
                        Bounds {
                            origin: point(bounds.origin.x, bounds.bottom() - h),
                            size: size(bounds.size.width, h),
                        }
                    };
                    if lvl > 0.005 {
                        paint_rounded_rect(window, filled, Shape::full(), fill_ink, None);
                    }
                    if let Some(p) = pk {
                        let mark = if horizontal {
                            Bounds {
                                origin: point(
                                    bounds.origin.x + bounds.size.width * p - px(1.),
                                    bounds.origin.y,
                                ),
                                size: size(px(2.), bounds.size.height),
                            }
                        } else {
                            Bounds {
                                origin: point(
                                    bounds.origin.x,
                                    bounds.bottom() - bounds.size.height * p - px(1.),
                                ),
                                size: size(bounds.size.width, px(2.)),
                            }
                        };
                        paint_rounded_rect(window, mark, px(1.), peak_ink, None);
                    }
                },
            )
            .size_full(),
        );

    match label {
        Some(text) if horizontal => row()
            .gap(Space::SM)
            .w_full()
            .child(apply_text(div(), TextRole::Meta).w(px(40.)).child(text))
            .child(div().flex_1().child(meter)),
        Some(text) => col()
            .gap(Space::XXS)
            .items_center()
            .child(meter)
            .child(apply_text(div(), TextRole::Meta).child(text)),
        None => meter,
    }
}

/// Live-updating metric readout adapting cleanly between `Compact` and `Detailed` modes.
pub fn live_metric_card(
    title: impl Into<SharedString>,
    value: impl Into<SharedString>,
    unit: impl Into<SharedString>,
    trend: &[f64],
    role: Role,
    mode: PresentationMode,
) -> Div {
    let title: SharedString = title.into();
    let value: SharedString = value.into();
    let unit: SharedString = unit.into();

    if mode == PresentationMode::Compact {
        apply_surface(row().gap(Space::SM), SurfaceRole::Content)
            .px(Space::MD)
            .py(Space::XS)
            .rounded(Shape::md())
            .child(apply_text(div(), TextRole::Meta).child(title))
            .child(
                apply_text(div(), TextRole::Label)
                    .text_color(color(role))
                    .child(format!("{value}{unit}")),
            )
            .child(spacer())
            .child(sparkline(trend, role, 64., 18.))
    } else {
        apply_surface(col().gap(Space::SM), SurfaceRole::Content)
            .p(Space::MD)
            .rounded(Shape::lg())
            .min_w(px(180.))
            .child(
                row()
                    .gap(Space::SM)
                    .child(apply_text(div(), TextRole::Meta).child(title))
                    .child(spacer())
                    .child(sparkline(trend, role, 72., 20.)),
            )
            .child(
                row()
                    .gap(Space::XXS)
                    .items_baseline()
                    .child(
                        apply_text(div(), TextRole::Hero)
                            .text_color(color(role))
                            .child(value),
                    )
                    .child(apply_text(div(), TextRole::Meta).child(unit)),
            )
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn normalize_sample_handles_bounds_and_nan() {
        assert_eq!(normalize_sample(50., 0., 100.), 0.5);
        assert_eq!(normalize_sample(150., 0., 100.), 1.0);
        assert_eq!(normalize_sample(-10., 0., 100.), 0.0);
        assert_eq!(normalize_sample(f64::NAN, 0., 100.), 0.0);
        assert_eq!(normalize_sample(50., 100., 100.), 0.0);
    }

    #[test]
    fn downsample_series_preserves_peaks_troughs_and_gaps() {
        let mut dense: Vec<Option<f32>> = (0..50_000).map(|_| Some(0.5)).collect();
        dense[10_000] = Some(0.99);
        dense[20_000] = Some(0.01);
        for slot in dense.iter_mut().take(31_000).skip(30_000) {
            *slot = None;
        }
        let reduced = downsample_series(&dense, 400);
        assert!(reduced.len() <= 400);
        assert!(reduced.contains(&Some(0.99)));
        assert!(reduced.contains(&Some(0.01)));
        assert!(reduced.iter().any(Option::is_none));
    }
}
