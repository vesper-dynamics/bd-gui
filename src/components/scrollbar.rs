//! Smooth, proportional, draggable vertical scrollbar for `UniformListScrollHandle`.

use crate::{Role, color};
use gpui::{
    Bounds, Context, Div, MouseButton, MouseDownEvent, MouseMoveEvent, MouseUpEvent, Pixels,
    Stateful, UniformListScrollHandle, canvas, div, fill, point, prelude::*, px, size,
};
use std::cell::Cell;
use std::rc::Rc;

/// Persistent drag & layout state for one smooth vertical scrollbar.
#[derive(Clone, Default)]
pub struct ScrollbarState {
    bounds: Rc<Cell<Bounds<Pixels>>>,
    dragging: Rc<Cell<bool>>,
    grab_offset_y: Rc<Cell<f32>>,
}

impl ScrollbarState {
    /// Create a fresh scrollbar state.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }
}

/// Render a smooth, proportional, draggable vertical scrollbar bound to `scroll`.
pub fn render_scrollbar<V: 'static>(
    id: &'static str,
    scroll: UniformListScrollHandle,
    state: ScrollbarState,
    cx: &mut Context<V>,
) -> Stateful<Div> {
    let bounds_prepaint = state.bounds.clone();
    let scroll_paint = scroll.clone();
    let dragging_paint = state.dragging.clone();

    let scroll_down = scroll.clone();
    let state_down = state.clone();

    let scroll_move = scroll.clone();
    let state_move = state.clone();

    let dragging_up = state.dragging.clone();
    let dragging_up_out = state.dragging.clone();

    div()
        .id(id)
        .w(px(12.))
        .flex_none()
        .h_full()
        .bg(color(Role::Panel))
        .border_l_1()
        .border_color(color(Role::Border))
        .cursor_pointer()
        .on_mouse_down(
            MouseButton::Left,
            cx.listener(move |_this, event: &MouseDownEvent, _window, cx| {
                let bounds = state_down.bounds.get();
                let track_h = f32::from(bounds.size.height);
                if track_h <= 1.0 {
                    return;
                }
                let (max_y, thumb_y, thumb_h) = thumb_metrics(&scroll_down, track_h);
                if max_y <= 0.0 {
                    return;
                }
                let local_y =
                    (f32::from(event.position.y) - f32::from(bounds.origin.y)).clamp(0.0, track_h);

                state_down.dragging.set(true);
                if local_y >= thumb_y && local_y <= thumb_y + thumb_h {
                    // Grabbed the thumb itself: preserve exact click offset inside thumb.
                    state_down.grab_offset_y.set(local_y - thumb_y);
                } else {
                    // Clicked the track: center the thumb at pointer and scroll immediately.
                    state_down.grab_offset_y.set(thumb_h * 0.5);
                    scroll_to_thumb_top(&scroll_down, local_y - thumb_h * 0.5, track_h, thumb_h);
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
                let track_h = f32::from(bounds.size.height);
                if track_h <= 1.0 {
                    return;
                }
                let (max_y, _, thumb_h) = thumb_metrics(&scroll_move, track_h);
                if max_y <= 0.0 {
                    return;
                }
                let local_y = f32::from(event.position.y) - f32::from(bounds.origin.y);
                let desired_top = local_y - state_move.grab_offset_y.get();
                scroll_to_thumb_top(&scroll_move, desired_top, track_h, thumb_h);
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
        .child(
            canvas(
                move |bounds, _window, _cx| {
                    bounds_prepaint.set(bounds);
                },
                move |bounds, (), window, _cx| {
                    let track_h = f32::from(bounds.size.height);
                    if track_h <= 4.0 {
                        return;
                    }
                    let (max_y, thumb_y, thumb_h) = thumb_metrics(&scroll_paint, track_h);
                    if max_y <= 0.0 {
                        return;
                    }
                    let pad_x = px(2.5);
                    let thumb_w = (bounds.size.width - pad_x * 2.0).max(px(4.));
                    let thumb_bounds = Bounds::new(
                        point(bounds.origin.x + pad_x, bounds.origin.y + px(thumb_y)),
                        size(thumb_w, px(thumb_h)),
                    );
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

fn thumb_metrics(scroll: &UniformListScrollHandle, track_h: f32) -> (f32, f32, f32) {
    let state = scroll.0.borrow();
    let max_y = f32::from(state.base_handle.max_offset().y);
    let viewport_h = f32::from(state.base_handle.bounds().size.height).max(track_h);
    let offset = -f32::from(state.base_handle.offset().y);
    thumb_geometry(viewport_h, max_y, offset, track_h)
        .map_or((0.0, 0.0, track_h), |(top, height)| (max_y, top, height))
}

fn scroll_to_thumb_top(
    scroll: &UniformListScrollHandle,
    thumb_top: f32,
    track_h: f32,
    thumb_h: f32,
) {
    let state = scroll.0.borrow();
    let max_y = f32::from(state.base_handle.max_offset().y).max(0.0);
    if max_y <= 0.0 {
        return;
    }
    let travel = track_h - thumb_h;
    if !travel.is_finite() || travel <= 0.0 || !thumb_top.is_finite() {
        return;
    }
    let frac = (thumb_top / travel).clamp(0.0, 1.0);
    let current = state.base_handle.offset();
    state
        .base_handle
        .set_offset(point(current.x, px(-(frac * max_y))));
}

#[test]
fn tiny_tracks_and_endpoints_are_bounded() {
    assert_eq!(thumb_geometry(100., 1000., 1000., 12.), Some((0., 12.)));
    assert_eq!(thumb_geometry(100., 100., 0., 100.), Some((0., 50.)));
    assert_eq!(thumb_geometry(100., 100., 100., 100.), Some((50., 50.)));
    assert_eq!(thumb_geometry(100., 0., 0., 100.), None);
    assert_eq!(thumb_geometry(100., 100., f32::NAN, 100.), None);
}
