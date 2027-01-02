//! Filmstrip thumbnail displays for compact and large media timelines.

use crate::{
    appearance::{
        BorderRole, Shape, Space, SurfaceRole, TextRole, apply_surface, apply_text, border_style,
        color, palette,
    },
    primitives::{drawing::graphic_image, focus::focus_ring},
};
use bd_theme::Role;
use gpui::{
    App, Div, ElementId, ObjectFit, RenderImage, ScrollHandle, SharedString, Window, div,
    prelude::*, px,
};
use std::{ops::Range, rc::Rc, sync::Arc};

/// Frame slot for [`thumbnail_strip`] and [`virtual_thumbnail_strip`].
#[derive(Clone)]
pub struct ThumbnailSlot {
    /// Timecode or frame label.
    pub label: SharedString,
    /// Optional decoded frame image supplied by the host engine.
    pub image: Option<Arc<RenderImage>>,
}

/// Compute the visible index range `(start..end)` for a horizontal strip of
/// uniform `item_stride_px` slots given `scroll_x_px` and `viewport_width_px`.
pub fn visible_thumbnail_range(
    total: usize,
    scroll_x_px: f32,
    viewport_width_px: f32,
    item_stride_px: f32,
    overscan: usize,
) -> Range<usize> {
    if total == 0 || !item_stride_px.is_finite() || item_stride_px <= 0. {
        return 0..0;
    }
    let sx = if scroll_x_px.is_finite() {
        scroll_x_px.max(0.)
    } else {
        0.
    };
    let vw = if viewport_width_px.is_finite() && viewport_width_px > 0. {
        viewport_width_px
    } else {
        item_stride_px * 8.
    };
    let first = (sx / item_stride_px).floor() as usize;
    let visible_count = (vw / item_stride_px).ceil() as usize + 1;
    let start = first.saturating_sub(overscan).min(total);
    let end = first
        .saturating_add(visible_count)
        .saturating_add(overscan)
        .min(total);
    start..end
}

type SelectCallback = Rc<dyn Fn(usize, &mut Window, &mut App)>;

fn render_slot(
    id_prefix: &'static str,
    idx: usize,
    slot: &ThumbnailSlot,
    is_active: bool,
    w: f32,
    h: f32,
    cb: SelectCallback,
) -> impl IntoElement {
    focus_ring(
        apply_surface(div().id((id_prefix, idx)), SurfaceRole::Raised)
            .flex_none()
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
}

/// Horizontal filmstrip of preview frames or timecode placeholders.
pub fn thumbnail_strip(
    id_prefix: &'static str,
    slots: &[ThumbnailSlot],
    active: Option<usize>,
    height: f32,
    on_select: impl Fn(usize, &mut Window, &mut App) + 'static,
) -> Div {
    let cb: SelectCallback = Rc::new(on_select);
    let h = height.max(36.);
    let w = (h * 1.6).round();
    div()
        .flex()
        .items_center()
        .gap(Space::XXS)
        .overflow_hidden()
        .children(slots.iter().enumerate().map(|(idx, slot)| {
            render_slot(id_prefix, idx, slot, active == Some(idx), w, h, cb.clone())
        }))
}

/// Horizontally scrollable filmstrip that windows rendering to the visible
/// viewport plus overscan for large collections while preserving stable slot indices.
#[allow(clippy::too_many_arguments)]
pub fn virtual_thumbnail_strip(
    id: impl Into<ElementId>,
    id_prefix: &'static str,
    slots: &[ThumbnailSlot],
    active: Option<usize>,
    height: f32,
    scroll: ScrollHandle,
    on_select: impl Fn(usize, &mut Window, &mut App) + 'static,
) -> impl IntoElement {
    let cb: SelectCallback = Rc::new(on_select);
    let h = height.max(36.);
    let w = (h * 1.6).round();
    let gap = f32::from(Space::XXS);
    let stride = w + gap;

    let scroll_x = -f32::from(scroll.offset().x);
    let viewport_w = f32::from(scroll.bounds().size.width);
    let range = if slots.len() <= crate::components::collections::VIRTUALIZE_THRESHOLD {
        0..slots.len()
    } else {
        visible_thumbnail_range(slots.len(), scroll_x, viewport_w, stride, 4)
    };
    let leading_px = (range.start as f32) * stride;
    let trailing_px = (slots.len().saturating_sub(range.end) as f32) * stride;

    div()
        .id(id)
        .w_full()
        .h(px(h + 4.))
        .overflow_x_scroll()
        .track_scroll(&scroll)
        .flex()
        .items_center()
        .when(leading_px > 0., |d| {
            d.child(div().flex_none().w(px(leading_px)).h(px(1.)))
        })
        .child(
            div()
                .flex_none()
                .flex()
                .items_center()
                .gap(Space::XXS)
                .children(range.map(|idx| {
                    render_slot(
                        id_prefix,
                        idx,
                        &slots[idx],
                        active == Some(idx),
                        w,
                        h,
                        cb.clone(),
                    )
                })),
        )
        .when(trailing_px > 0., |d| {
            d.child(div().flex_none().w(px(trailing_px)).h(px(1.)))
        })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn visible_thumbnail_range_windows_large_strips() {
        let r = visible_thumbnail_range(1_000, 0., 400., 80., 2);
        assert_eq!(r, 0..8);
        let mid = visible_thumbnail_range(1_000, 800., 400., 80., 2);
        assert_eq!(mid, 8..18);
        assert_eq!(visible_thumbnail_range(0, 0., 400., 80., 2), 0..0);
    }
}
