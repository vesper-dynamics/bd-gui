//! Production track headers and resolution-aware waveform displays.

use crate::{
    appearance::{
        ButtonVariant, InteractionState, Shape, Space, SurfaceRole, TextRole, apply_state,
        apply_surface, apply_text, color, palette,
    },
    components::{actions_ui::PresentationMode, monitoring::level_meter},
    primitives::{
        drawing::paint_rounded_rect,
        focus::focus_ring,
        layout::{row, spacer},
    },
};
use bd_theme::Role;
use gpui::{
    App, Bounds, Div, ElementId, SharedString, Stateful, Window, canvas, div, point, prelude::*,
    px, size,
};
use std::rc::Rc;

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
                    ButtonVariant::Danger
                } else {
                    ButtonVariant::Ghost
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
            row()
                .gap(Space::XS)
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

/// Downsample waveform peak amplitudes to at most `max_bars` buckets using peak-max
/// aggregation so dense audio buffers preserve transient peaks without excess quads.
fn downsample_peaks(peaks: &[f32], max_bars: usize) -> Vec<f32> {
    if peaks.is_empty() || max_bars == 0 {
        return Vec::new();
    }
    let clean = |v: f32| {
        if v.is_finite() {
            v.clamp(0.04, 1.)
        } else {
            0.04
        }
    };
    if peaks.len() <= max_bars {
        return peaks.iter().copied().map(clean).collect();
    }
    let mut out = Vec::with_capacity(max_bars);
    let len = peaks.len();
    for bucket in 0..max_bars {
        let start = (bucket * len) / max_bars;
        let end = (((bucket + 1) * len) / max_bars).max(start + 1).min(len);
        let mut peak = 0.04_f32;
        for &sample in &peaks[start..end] {
            peak = peak.max(clean(sample));
        }
        out.push(peak);
    }
    out
}

/// Symmetric audio waveform display with played progress and optional selection range highlight.
/// Automatically downsamples dense peak slices to match rendered pixel width.
pub fn waveform_view(
    peaks: &[f32],
    progress: f32,
    selection: Option<(f32, f32)>,
    role: Role,
    height: f32,
) -> Div {
    // Pre-cap extreme buffers before transferring into the paint closure; the paint
    // pass refines down to the exact rendered pixel width.
    let pre_capped = downsample_peaks(peaks, 2048);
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
                if pre_capped.is_empty() {
                    return;
                }
                let max_bars = ((f32::from(bounds.size.width) / 2.5).floor() as usize).max(16);
                let bars = downsample_peaks(&pre_capped, max_bars);
                let step = f32::from(bounds.size.width) / (bars.len() as f32);
                let bar_w = (step * 0.65).clamp(1.5, 4.);
                let mid_y = bounds.origin.y + bounds.size.height / 2.;
                let max_half = f32::from(bounds.size.height) * 0.44;
                for (i, amp) in bars.iter().enumerate() {
                    let frac = (i as f32 + 0.5) / (bars.len() as f32);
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn downsample_peaks_preserves_transients_and_bounds_bar_count() {
        let mut peaks = vec![0.2_f32; 50_000];
        peaks[12_345] = 0.98;
        let out = downsample_peaks(&peaks, 200);
        assert_eq!(out.len(), 200);
        assert!(out.iter().any(|&v| (v - 0.98).abs() < 1e-5));
        assert!(downsample_peaks(&[], 100).is_empty());
        assert_eq!(downsample_peaks(&[f32::NAN, 1.5], 10), vec![0.04, 1.0]);
    }
}
