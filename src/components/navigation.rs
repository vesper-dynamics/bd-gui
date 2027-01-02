//! Navigation components: tab strips, breadcrumbs, action palettes, and pagination.

use crate::{
    appearance::{
        BorderRole, ButtonVariant, InteractionState, Shape, Space, SurfaceRole, TextRole,
        apply_state, apply_surface, apply_text, border_style, color,
    },
    components::{actions_ui::PresentationMode, controls::kbd, icons::Icon},
    primitives::{
        drawing::icon_glyph,
        focus::focus_ring,
        layout::{row, spacer},
    },
};
use bd_theme::Role;
use gpui::{
    App, Div, ElementId, ScrollHandle, SharedString, Stateful, Window, div, prelude::*, px,
};
use std::{cell::Cell, rc::Rc};

/// Descriptor for one tab in a [`tab_strip`].
#[derive(Debug, Clone)]
pub struct TabItem {
    /// Visible tab label.
    pub label: SharedString,
    /// Optional leading icon.
    pub icon: Option<Icon>,
}

/// Tab strip adapting between compact and detailed presentations. When tabs need
/// more room than they have, the strip scrolls and keeps the active tab in view.
pub fn tab_strip(
    id_prefix: &'static str,
    tabs: &[TabItem],
    active: usize,
    mode: PresentationMode,
    on_select: impl Fn(usize, &mut Window, &mut App) + 'static,
) -> Div {
    let cb = Rc::new(on_select);
    let pad_x = match mode {
        PresentationMode::Compact => Space::SM,
        PresentationMode::Detailed => Space::MD,
    };
    let tabs = tabs
        .iter()
        .enumerate()
        .map(|(index, tab)| {
            let cb = cb.clone();
            let is_active = index == active;
            focus_ring(
                apply_state(
                    div(),
                    ButtonVariant::Ghost,
                    if is_active {
                        InteractionState::selected()
                    } else {
                        InteractionState::resting()
                    },
                )
                .id((id_prefix, index))
                .role(gpui::Role::Tab)
                .aria_label(tab.label.clone())
                .aria_selected(is_active)
                .tab_index(0)
                .flex_none()
                .px(pad_x)
                .py(Space::XS)
                .rounded(Shape::md())
                .flex()
                .items_center()
                .gap(Space::XS)
                .on_click(move |_, w, cx| cb(index, w, cx))
                .when_some(tab.icon, |d, icon| {
                    d.child(icon_glyph(
                        icon,
                        px(14.),
                        color(if is_active { Role::Accent } else { Role::Muted }),
                    ))
                })
                .child(apply_text(div(), TextRole::Label).child(tab.label.clone())),
            )
        })
        .collect();
    div()
        .flex()
        .items_center()
        .min_w(px(0.))
        .overflow_hidden()
        .child(ScrollingTabs {
            id: (ElementId::from(id_prefix), "tabs").into(),
            tabs,
            active,
        })
}

/// Horizontally scrolling tab row that reveals a newly active tab.
#[derive(IntoElement)]
struct ScrollingTabs {
    id: ElementId,
    tabs: Vec<Stateful<Div>>,
    active: usize,
}

#[derive(Clone, Default)]
struct TabScroll {
    handle: ScrollHandle,
    revealed: Rc<Cell<Option<usize>>>,
}

impl RenderOnce for ScrollingTabs {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let scroll = window
            .use_keyed_state(self.id.clone(), cx, |_, _| TabScroll::default())
            .read(cx)
            .clone();
        if scroll.revealed.replace(Some(self.active)) != Some(self.active) {
            scroll.handle.scroll_to_item(self.active);
        }
        div()
            .id(self.id)
            .flex()
            .items_center()
            .gap(Space::XXS)
            .min_w(px(0.))
            .overflow_x_scroll()
            .track_scroll(&scroll.handle)
            .children(self.tabs)
    }
}

/// Path/hierarchy breadcrumb trail with chevron separators.
pub fn breadcrumbs(
    id_prefix: &'static str,
    segments: &[SharedString],
    on_navigate: impl Fn(usize, &mut Window, &mut App) + 'static,
) -> Div {
    let cb = Rc::new(on_navigate);
    let last = segments.len().saturating_sub(1);
    let mut trail = row().gap(Space::XXS).min_w(px(0.)).overflow_hidden();
    for (index, segment) in segments.iter().enumerate() {
        let is_current = index == last;
        if index > 0 {
            trail = trail.child(icon_glyph(Icon::ChevronRight, px(13.), color(Role::Muted)));
        }
        let cb = cb.clone();
        trail = trail.child(focus_ring(
            div()
                .id((id_prefix, index))
                .role(gpui::Role::Button)
                .aria_label(segment.clone())
                .tab_index(0)
                .px(Space::XS)
                .py(Space::XXS)
                .rounded(Shape::xs())
                .cursor_pointer()
                .hover(|d| d.bg(color(Role::Hover)))
                .on_click(move |_, w, cx| cb(index, w, cx))
                .child(
                    apply_text(
                        div(),
                        if is_current {
                            TextRole::Label
                        } else {
                            TextRole::Meta
                        },
                    )
                    .child(segment.clone()),
                ),
        ));
    }
    trail
}

/// Entry in an [`action_palette`].
#[derive(Debug, Clone)]
pub struct PaletteItem {
    /// Action title.
    pub label: SharedString,
    /// Optional supporting category or description.
    pub detail: Option<SharedString>,
    /// Optional keyboard shortcut hint.
    pub shortcut: Option<SharedString>,
    /// Whether the action can currently be invoked.
    pub enabled: bool,
}

/// Action/command palette list displaying selectable entries with optional shortcut keycaps.
pub fn action_palette(
    id_prefix: &'static str,
    items: &[PaletteItem],
    selected: usize,
    on_select: impl Fn(usize, &mut Window, &mut App) + 'static,
) -> Div {
    let cb = Rc::new(on_select);
    apply_surface(div(), SurfaceRole::Overlay)
        .p(Space::XS)
        .rounded(Shape::lg())
        .flex()
        .flex_col()
        .gap(Space::XXS)
        .children(items.iter().enumerate().map(|(index, item)| {
            let cb = cb.clone();
            let state = if !item.enabled {
                InteractionState::disabled()
            } else if index == selected {
                InteractionState::selected()
            } else {
                InteractionState::resting()
            };
            let row = apply_state(div(), ButtonVariant::Ghost, state)
                .id((id_prefix, index))
                .role(gpui::Role::Button)
                .aria_label(item.label.clone())
                .px(Space::MD)
                .py(Space::XS)
                .rounded(Shape::sm())
                .flex()
                .items_center()
                .gap(Space::SM)
                .child(apply_text(div(), TextRole::Label).child(item.label.clone()))
                .when_some(item.detail.clone(), |d, detail| {
                    d.child(apply_text(div(), TextRole::Meta).child(detail))
                })
                .child(spacer())
                .when_some(item.shortcut.clone(), |d, sc| d.child(kbd(sc)));
            if item.enabled {
                focus_ring(row.tab_index(0)).on_click(move |_, w, cx| cb(index, w, cx))
            } else {
                row
            }
        }))
}

/// Clamp a 1-based page index cleanly into `1..=total.max(1)`.
fn clamp_page(page: usize, total: usize) -> usize {
    page.clamp(1, total.max(1))
}

/// Boundary-safe pagination control (1-based `current_page` and `total_pages`).
pub fn pagination(
    id: impl Into<ElementId>,
    current_page: usize,
    total_pages: usize,
    on_page: impl Fn(usize, &mut Window, &mut App) + 'static,
) -> Div {
    let total = total_pages.max(1);
    let current = clamp_page(current_page, total);
    let can_prev = current > 1;
    let can_next = current < total;
    let cb = Rc::new(on_page);
    let cb_prev = cb.clone();
    let cb_next = cb;
    let _ = id.into();

    row()
        .gap(Space::XS)
        .px(Space::XS)
        .py(Space::XXS)
        .rounded(Shape::md())
        .border_1()
        .border_color(border_style(BorderRole::Hairline).color)
        .child(
            apply_state(
                div(),
                ButtonVariant::Ghost,
                if can_prev {
                    InteractionState::resting()
                } else {
                    InteractionState::disabled()
                },
            )
            .id("page-prev")
            .px(Space::SM)
            .py(Space::XXS)
            .rounded(Shape::sm())
            .when(can_prev, |d| {
                focus_ring(d.tab_index(0)).on_click(move |_, w, cx| cb_prev(current - 1, w, cx))
            })
            .child("Prev"),
        )
        .child(
            apply_text(div(), TextRole::Meta)
                .px(Space::SM)
                .child(format!("{current} / {total}")),
        )
        .child(
            apply_state(
                div(),
                ButtonVariant::Ghost,
                if can_next {
                    InteractionState::resting()
                } else {
                    InteractionState::disabled()
                },
            )
            .id("page-next")
            .px(Space::SM)
            .py(Space::XXS)
            .rounded(Shape::sm())
            .when(can_next, |d| {
                focus_ring(d.tab_index(0)).on_click(move |_, w, cx| cb_next(current + 1, w, cx))
            })
            .child("Next"),
        )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pagination_clamps_bounds() {
        assert_eq!(clamp_page(0, 5), 1);
        assert_eq!(clamp_page(9, 5), 5);
        assert_eq!(clamp_page(3, 0), 1);
    }
}
