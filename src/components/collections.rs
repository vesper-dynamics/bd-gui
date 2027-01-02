//! Collection components: tree rows, data tables, and responsive grids.
//!
//! Virtualized lists (`virtual_list`, `selectable_row`) and scrollbars (`scrollbar`)
//! remain in `components::interaction` and `components::scrollbar`.

use crate::{
    appearance::{
        BorderRole, ControlTone, InteractionState, Shape, Space, SurfaceRole, TextRole,
        apply_state, apply_surface, apply_text, border_style, color,
    },
    components::icons::Icon,
    primitives::{drawing::icon_glyph, focus::focus_ring},
};
use bd_theme::Role;
use gpui::{App, Div, ElementId, IntoElement, SharedString, Stateful, Window, div, prelude::*, px};
use std::rc::Rc;

/// Expandable indented tree row with separate expand/collapse toggle and selection intent.
#[allow(clippy::too_many_arguments)]
pub fn tree_row(
    id: impl Into<ElementId>,
    depth: usize,
    label: impl Into<SharedString>,
    expanded: bool,
    has_children: bool,
    selected: bool,
    on_toggle: impl Fn(&mut Window, &mut App) + 'static,
    on_select: impl Fn(&mut Window, &mut App) + 'static,
) -> Stateful<Div> {
    let label: SharedString = label.into();
    let indent = px((depth.min(8) as f32) * 16.);
    let state = if selected {
        InteractionState::selected()
    } else {
        InteractionState::resting()
    };
    focus_ring(
        apply_state(div(), ControlTone::Ghost, state)
            .id(id)
            .role(gpui::Role::TreeItem)
            .aria_label(label.clone())
            .aria_selected(selected)
            .tab_index(0)
            .pl(indent + Space::XS)
            .pr(Space::SM)
            .py(Space::XS)
            .rounded(Shape::sm())
            .flex()
            .items_center()
            .gap(Space::XS)
            .on_click(move |_, w, cx| on_select(w, cx))
            .child(if has_children {
                div()
                    .id("tree-toggle")
                    .size(px(18.))
                    .rounded(Shape::xs())
                    .flex()
                    .items_center()
                    .justify_center()
                    .cursor_pointer()
                    .hover(|d| d.bg(color(Role::Hover)))
                    .on_click(move |_, w, cx| {
                        cx.stop_propagation();
                        on_toggle(w, cx);
                    })
                    .child(apply_text(div(), TextRole::Meta).child(if expanded {
                        "▾"
                    } else {
                        "▸"
                    }))
                    .into_any_element()
            } else {
                div()
                    .size(px(18.))
                    .flex()
                    .items_center()
                    .justify_center()
                    .child(icon_glyph(Icon::Files, px(12.), color(Role::Muted)))
                    .into_any_element()
            })
            .child(apply_text(div(), TextRole::Label).truncate().child(label)),
    )
}

/// Column definition for [`data_table`].
#[derive(Debug, Clone)]
pub struct TableColumn {
    /// Column header label.
    pub label: SharedString,
    /// Relative flex weight (or fixed width when `width` is `Some`).
    pub width: Option<f32>,
    /// Right-align numeric/metric values.
    pub align_right: bool,
}

/// Sort direction for a [`data_table`] column.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SortOrder {
    /// Ascending order.
    Ascending,
    /// Descending order.
    Descending,
}

/// Structured data table with hairline header, optional sort indicators, and selectable rows.
pub fn data_table(
    id_prefix: &'static str,
    columns: &[TableColumn],
    rows: &[Vec<SharedString>],
    selected: Option<usize>,
    sort: Option<(usize, SortOrder)>,
    on_sort: impl Fn(usize, &mut Window, &mut App) + 'static,
    on_select: impl Fn(usize, &mut Window, &mut App) + 'static,
) -> Div {
    let sort_cb = Rc::new(on_sort);
    let select_cb = Rc::new(on_select);

    let header = div()
        .flex()
        .items_center()
        .px(Space::SM)
        .py(Space::XS)
        .border_b_1()
        .border_color(border_style(BorderRole::Hairline).color)
        .children(columns.iter().enumerate().map(|(col_idx, col)| {
            let sort_cb = sort_cb.clone();
            let indicator = match sort {
                Some((idx, SortOrder::Ascending)) if idx == col_idx => " ↑",
                Some((idx, SortOrder::Descending)) if idx == col_idx => " ↓",
                _ => "",
            };
            let mut cell = div()
                .id((id_prefix, col_idx))
                .cursor_pointer()
                .flex()
                .items_center()
                .when(col.align_right, |d| d.justify_end())
                .on_click(move |_, w, cx| sort_cb(col_idx, w, cx))
                .child(
                    apply_text(div(), TextRole::Meta).child(format!("{}{}", col.label, indicator)),
                );
            if let Some(w) = col.width {
                cell = cell.w(px(w)).flex_none();
            } else {
                cell = cell.flex_1().min_w(px(0.));
            }
            cell
        }));

    apply_surface(div(), SurfaceRole::Content)
        .rounded(Shape::lg())
        .flex()
        .flex_col()
        .overflow_hidden()
        .child(header)
        .children(rows.iter().enumerate().map(|(row_idx, cells)| {
            let select_cb = select_cb.clone();
            let is_selected = selected == Some(row_idx);
            let state = if is_selected {
                InteractionState::selected()
            } else {
                InteractionState::resting()
            };
            focus_ring(
                apply_state(div(), ControlTone::Ghost, state)
                    .id((id_prefix, 1000 + row_idx))
                    .role(gpui::Role::Row)
                    .aria_selected(is_selected)
                    .tab_index(0)
                    .px(Space::SM)
                    .py(Space::XS)
                    .flex()
                    .items_center()
                    .on_click(move |_, w, cx| select_cb(row_idx, w, cx))
                    .children(columns.iter().enumerate().map(|(col_idx, col)| {
                        let text = cells.get(col_idx).cloned().unwrap_or_default();
                        let mut cell = div()
                            .flex()
                            .items_center()
                            .when(col.align_right, |d| d.justify_end())
                            .child(apply_text(div(), TextRole::Label).truncate().child(text));
                        if let Some(w) = col.width {
                            cell = cell.w(px(w)).flex_none();
                        } else {
                            cell = cell.flex_1().min_w(px(0.));
                        }
                        cell
                    })),
            )
        }))
}

/// Responsive wrapping grid container for cards, thumbnails, or presets.
pub fn grid_view(gap: gpui::Pixels, items: impl IntoIterator<Item = impl IntoElement>) -> Div {
    div().flex().flex_wrap().gap(gap).children(items)
}
