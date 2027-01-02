//! Smooth, proportional, draggable vertical and horizontal scrollbars for
//! `UniformListScrollHandle` and `ScrollHandle`.

use crate::appearance::{BorderRole, Role, border_style, color};
use gpui::{
    Axis, Bounds, Context, Div, ElementId, MouseButton, MouseDownEvent, MouseMoveEvent,
    MouseUpEvent, Pixels, ScrollDelta, ScrollEvent, ScrollHandle, Stateful,
    UniformListScrollHandle, canvas, div, fill, point, prelude::*, px, size,
};
use std::cell::Cell;
use std::rc::Rc;

/// Persistent drag & layout state for one smooth scrollbar.
#[derive(Clone, Default)]
pub struct ScrollbarState {
    bounds: Rc<Cell<Bounds<Pixels>>>,
    dragging: Rc<Cell<bool>>,
    grab_offset: Rc<Cell<f32>>,
}

impl ScrollbarState {
    /// Create a fresh scrollbar state.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }
}

/// Convert a GPUI [`ScrollDelta`] into signed offset pixels along `axis`.
/// Positive values move toward the start (`0.0`); negative values move toward `-max_offset`.
fn wheel_scroll_delta(delta: ScrollDelta, axis: Axis, line_height_px: f32) -> f32 {
    let lh = if line_height_px.is_finite() && line_height_px > 0. {
        line_height_px
    } else {
        28.
    };
    let (dx, dy) = match delta {
        ScrollDelta::Lines(pt) => (pt.x * lh, pt.y * lh),
        ScrollDelta::Pixels(pt) => (f32::from(pt.x), f32::from(pt.y)),
    };
    let raw = match axis {
        Axis::Vertical => dy,
        Axis::Horizontal => {
            if dx.abs() > f32::EPSILON {
                dx
            } else {
                dy
            }
        }
    };
    if raw.is_finite() { raw } else { 0. }
}

/// A native scroll handle that a [`scrollbar`] can track and drive.
pub trait ScrollSource {
    /// The shared position behind this handle.
    fn scroll_handle(&self) -> ScrollHandle;
}

impl ScrollSource for ScrollHandle {
    fn scroll_handle(&self) -> ScrollHandle {
        self.clone()
    }
}

impl ScrollSource for UniformListScrollHandle {
    fn scroll_handle(&self) -> ScrollHandle {
        self.0.borrow().base_handle.clone()
    }
}

/// Smooth, proportional, draggable scrollbar for a scroll container
/// ([`ScrollHandle`]) or a virtual list ([`UniformListScrollHandle`]).
///
/// Tracks live viewport size, content extent, and scroll offset on every paint.
/// Dragging, clicking the track, or wheeling over the scrollbar updates the
/// bound scroll container in lockstep.
pub fn scrollbar<V: 'static>(
    id: impl Into<ElementId>,
    scroll: &impl ScrollSource,
    axis: Axis,
    state: ScrollbarState,
    cx: &mut Context<V>,
) -> Stateful<Div> {
    let scroll = scroll.scroll_handle();
    let bounds_prepaint = state.bounds.clone();
    let scroll_paint = scroll.clone();
    let dragging_paint = state.dragging.clone();

    let scroll_down = scroll.clone();
    let state_down = state.clone();

    let scroll_move = scroll.clone();
    let state_move = state.clone();

    let scroll_wheel = scroll;
    let dragging_up = state.dragging.clone();
    let dragging_up_out = state.dragging.clone();

    let base = match axis {
        Axis::Vertical => div()
            .id(id)
            .w(px(12.))
            .flex_none()
            .h_full()
            .bg(color(Role::Panel))
            .border_l_1()
            .border_color(border_style(BorderRole::Hairline).color),
        Axis::Horizontal => div()
            .id(id)
            .h(px(12.))
            .flex_none()
            .w_full()
            .bg(color(Role::Panel))
            .border_t_1()
            .border_color(border_style(BorderRole::Hairline).color),
    };

    base.cursor_pointer()
        .on_mouse_down(
            MouseButton::Left,
            cx.listener(move |_this, event: &MouseDownEvent, _window, cx| {
                let bounds = state_down.bounds.get();
                let (track_len, local_pos) = track_and_local(bounds, event.position, axis);
                if track_len <= 1.0 {
                    return;
                }
                let (max_ext, thumb_pos, thumb_len) =
                    handle_thumb_metrics(&scroll_down, axis, track_len);
                if max_ext <= 0.0 {
                    return;
                }
                let local_pos = local_pos.clamp(0.0, track_len);
                state_down.dragging.set(true);
                if local_pos >= thumb_pos && local_pos <= thumb_pos + thumb_len {
                    state_down.grab_offset.set(local_pos - thumb_pos);
                } else {
                    state_down.grab_offset.set(thumb_len * 0.5);
                    scroll_handle_to_thumb_pos(
                        &scroll_down,
                        axis,
                        local_pos - thumb_len * 0.5,
                        track_len,
                        thumb_len,
                    );
                    cx.notify();
                }
            }),
        )
        .on_mouse_move(
            cx.listener(move |_this, event: &MouseMoveEvent, _window, cx| {
                if !state_move.dragging.get() {
                    return;
                }
                if event.pressed_button != Some(MouseButton::Left) {
                    state_move.dragging.set(false);
                    return;
                }
                let bounds = state_move.bounds.get();
                let (track_len, local_pos) = track_and_local(bounds, event.position, axis);
                if track_len <= 1.0 {
                    return;
                }
                let (max_ext, _, thumb_len) = handle_thumb_metrics(&scroll_move, axis, track_len);
                if max_ext <= 0.0 {
                    return;
                }
                let desired = local_pos - state_move.grab_offset.get();
                scroll_handle_to_thumb_pos(&scroll_move, axis, desired, track_len, thumb_len);
                cx.notify();
            }),
        )
        .on_mouse_up(
            MouseButton::Left,
            cx.listener(move |_this, _event: &MouseUpEvent, _window, cx| {
                if dragging_up.replace(false) {
                    cx.notify();
                }
            }),
        )
        .on_mouse_up_out(
            MouseButton::Left,
            cx.listener(move |_this, _event: &MouseUpEvent, _window, cx| {
                if dragging_up_out.replace(false) {
                    cx.notify();
                }
            }),
        )
        .on_scroll(cx.listener(move |_this, event: &ScrollEvent, _window, cx| {
            let delta = wheel_scroll_delta(event.delta, axis, 32.);
            if delta == 0. {
                return;
            }
            let max = scroll_wheel.max_offset();
            let current = scroll_wheel.offset();
            match axis {
                Axis::Vertical => {
                    let max_y = f32::from(max.y).max(0.0);
                    if max_y <= 0.0 {
                        return;
                    }
                    let next_y = (f32::from(current.y) + delta).clamp(-max_y, 0.0);
                    scroll_wheel.set_offset(point(current.x, px(next_y)));
                }
                Axis::Horizontal => {
                    let max_x = f32::from(max.x).max(0.0);
                    if max_x <= 0.0 {
                        return;
                    }
                    let next_x = (f32::from(current.x) + delta).clamp(-max_x, 0.0);
                    scroll_wheel.set_offset(point(px(next_x), current.y));
                }
            }
            cx.stop_propagation();
            cx.notify();
        }))
        .child(
            canvas(
                move |bounds, _window, _cx| {
                    bounds_prepaint.set(bounds);
                },
                move |bounds, (), window, _cx| {
                    let track_len = match axis {
                        Axis::Vertical => f32::from(bounds.size.height),
                        Axis::Horizontal => f32::from(bounds.size.width),
                    };
                    if track_len <= 4.0 {
                        return;
                    }
                    let (max_ext, thumb_pos, thumb_len) =
                        handle_thumb_metrics(&scroll_paint, axis, track_len);
                    if max_ext <= 0.0 {
                        return;
                    }
                    let pad = px(2.5);
                    let thumb_bounds = match axis {
                        Axis::Vertical => {
                            let thumb_w = (bounds.size.width - pad * 2.0).max(px(4.));
                            Bounds::new(
                                point(bounds.origin.x + pad, bounds.origin.y + px(thumb_pos)),
                                size(thumb_w, px(thumb_len)),
                            )
                        }
                        Axis::Horizontal => {
                            let thumb_h = (bounds.size.height - pad * 2.0).max(px(4.));
                            Bounds::new(
                                point(bounds.origin.x + px(thumb_pos), bounds.origin.y + pad),
                                size(px(thumb_len), thumb_h),
                            )
                        }
                    };
                    let thumb_color = if dragging_paint.get() {
                        color(Role::Accent)
                    } else {
                        color(Role::Muted)
                    };
                    window.paint_quad(fill(thumb_bounds, thumb_color).corner_radii(px(3.5)));
                },
            )
            .size_full(),
        )
}

/// Compute the thumb geometry in logical pixels. Invalid or empty tracks
/// produce no scrollable thumb; short tracks never panic.
pub fn thumb_geometry(
    viewport: f32,
    max_offset: f32,
    offset: f32,
    track: f32,
) -> Option<(f32, f32)> {
    if ![viewport, max_offset, offset, track]
        .iter()
        .all(|v| v.is_finite())
        || viewport <= 0.0
        || max_offset <= 0.0
        || track <= 0.0
    {
        return None;
    }
    let height = ((viewport / (viewport + max_offset)) * track).clamp(28.0_f32.min(track), track);
    let top = (offset.clamp(0.0, max_offset) / max_offset) * (track - height);
    Some((top, height))
}

fn track_and_local(
    bounds: Bounds<Pixels>,
    position: gpui::Point<Pixels>,
    axis: Axis,
) -> (f32, f32) {
    match axis {
        Axis::Vertical => (
            f32::from(bounds.size.height),
            f32::from(position.y) - f32::from(bounds.origin.y),
        ),
        Axis::Horizontal => (
            f32::from(bounds.size.width),
            f32::from(position.x) - f32::from(bounds.origin.x),
        ),
    }
}

fn handle_thumb_metrics(scroll: &ScrollHandle, axis: Axis, track_len: f32) -> (f32, f32, f32) {
    let (max_ext, viewport, offset) = match axis {
        Axis::Vertical => (
            f32::from(scroll.max_offset().y),
            f32::from(scroll.bounds().size.height).max(track_len),
            -f32::from(scroll.offset().y),
        ),
        Axis::Horizontal => (
            f32::from(scroll.max_offset().x),
            f32::from(scroll.bounds().size.width).max(track_len),
            -f32::from(scroll.offset().x),
        ),
    };
    thumb_geometry(viewport, max_ext, offset, track_len)
        .map_or((0.0, 0.0, track_len), |(pos, len)| (max_ext, pos, len))
}

fn scroll_handle_to_thumb_pos(
    scroll: &ScrollHandle,
    axis: Axis,
    thumb_pos: f32,
    track_len: f32,
    thumb_len: f32,
) {
    let max_ext = match axis {
        Axis::Vertical => f32::from(scroll.max_offset().y).max(0.0),
        Axis::Horizontal => f32::from(scroll.max_offset().x).max(0.0),
    };
    if max_ext <= 0.0 {
        return;
    }
    let travel = track_len - thumb_len;
    if !travel.is_finite() || travel <= 0.0 || !thumb_pos.is_finite() {
        return;
    }
    let frac = (thumb_pos / travel).clamp(0.0, 1.0);
    let current = scroll.offset();
    match axis {
        Axis::Vertical => scroll.set_offset(point(current.x, px(-(frac * max_ext)))),
        Axis::Horizontal => scroll.set_offset(point(px(-(frac * max_ext)), current.y)),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tiny_tracks_and_endpoints_are_bounded() {
        assert_eq!(thumb_geometry(100., 1000., 1000., 12.), Some((0., 12.)));
        assert_eq!(thumb_geometry(100., 100., 0., 100.), Some((0., 50.)));
        assert_eq!(thumb_geometry(100., 100., 100., 100.), Some((50., 50.)));
        assert_eq!(thumb_geometry(100., 0., 0., 100.), None);
        assert_eq!(thumb_geometry(100., 100., f32::NAN, 100.), None);
    }

    #[test]
    fn wheel_delta_maps_vertical_and_horizontal_cleanly() {
        assert_eq!(
            wheel_scroll_delta(ScrollDelta::Lines(point(0., -2.)), Axis::Vertical, 30.),
            -60.
        );
        // Vertical wheel over a horizontal scrollbar scrolls horizontally.
        assert_eq!(
            wheel_scroll_delta(ScrollDelta::Lines(point(0., -2.)), Axis::Horizontal, 30.),
            -60.
        );
        // Explicit horizontal wheel delta takes priority on horizontal scrollbars.
        assert_eq!(
            wheel_scroll_delta(
                ScrollDelta::Pixels(point(px(24.), px(-8.))),
                Axis::Horizontal,
                30.
            ),
            24.
        );
        assert_eq!(
            wheel_scroll_delta(
                ScrollDelta::Lines(point(f32::NAN, f32::NAN)),
                Axis::Vertical,
                30.
            ),
            0.
        );
    }
}
