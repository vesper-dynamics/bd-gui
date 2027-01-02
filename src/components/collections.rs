//! Collection components: tree rows, data tables, responsive grids, and
//! unified virtualized variants built on `interaction::virtual_list` and
//! `scrollbar::render_scrollbar`.

use crate::{
    appearance::{
        BorderRole, ControlTone, InteractionState, Shape, Space, SurfaceRole, TextRole,
        apply_state, apply_surface, apply_text, border_style, color,
    },
    components::{
        icons::Icon,
        interaction::virtual_list,
        scrollbar::{ScrollbarState, render_scrollbar},
    },
    primitives::{drawing::icon_glyph, focus::focus_ring},
};
use bd_theme::Role;
use gpui::{
    App, Context, Div, ElementId, IntoElement, SharedString, Stateful, UniformListScrollHandle,
    Window, div, prelude::*, px,
};
use std::rc::Rc;

/// Item count above which collections should switch from direct rendering to
/// viewport virtualization. Small collections avoid virtualization overhead.
pub const VIRTUALIZE_THRESHOLD: usize = 64;

/// Whether a collection with `count` items benefits from viewport virtualization.
pub const fn should_virtualize(count: usize) -> bool {
    count > VIRTUALIZE_THRESHOLD
}

/// Number of virtualized grid rows needed for `item_count` items across `columns`.
pub const fn grid_row_count(item_count: usize, columns: usize) -> usize {
    let cols = if columns == 0 { 1 } else { columns };
    item_count.div_ceil(cols)
}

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

/// Column definition for [`data_table`] and [`virtual_data_table`].
#[derive(Debug, Clone)]
pub struct TableColumn {
    /// Column header label.
    pub label: SharedString,
    /// Relative flex weight (or fixed width when `width` is `Some`).
    pub width: Option<f32>,
    /// Right-align numeric/metric values.
    pub align_right: bool,
}

/// Sort direction for a [`data_table`] or [`virtual_data_table`] column.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SortOrder {
    /// Ascending order.
    Ascending,
    /// Descending order.
    Descending,
}

type IndexCallback = Rc<dyn Fn(usize, &mut Window, &mut App)>;

fn render_table_header(
    id_prefix: &'static str,
    columns: &[TableColumn],
    sort: Option<(usize, SortOrder)>,
    on_sort: IndexCallback,
) -> Div {
    div()
        .flex()
        .items_center()
        .px(Space::SM)
        .py(Space::XS)
        .border_b_1()
        .border_color(border_style(BorderRole::Hairline).color)
        .children(columns.iter().enumerate().map(|(col_idx, col)| {
            let sort_cb = on_sort.clone();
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
        }))
}

fn render_table_row(
    id_prefix: &'static str,
    row_idx: usize,
    columns: &[TableColumn],
    cells: &[SharedString],
    is_selected: bool,
    on_select: IndexCallback,
) -> Stateful<Div> {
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
            .h(crate::scale_font(px(28.)))
            .px(Space::SM)
            .flex()
            .items_center()
            .on_click(move |_, w, cx| on_select(row_idx, w, cx))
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
}

/// Structured data table with hairline header, optional sort indicators, and selectable rows.
/// Best suited for compact tables (`<= VIRTUALIZE_THRESHOLD` rows); use [`virtual_data_table`]
/// for larger datasets.
pub fn data_table(
    id_prefix: &'static str,
    columns: &[TableColumn],
    rows: &[Vec<SharedString>],
    selected: Option<usize>,
    sort: Option<(usize, SortOrder)>,
    on_sort: impl Fn(usize, &mut Window, &mut App) + 'static,
    on_select: impl Fn(usize, &mut Window, &mut App) + 'static,
) -> Div {
    let sort_cb: IndexCallback = Rc::new(on_sort);
    let select_cb: IndexCallback = Rc::new(on_select);

    apply_surface(div(), SurfaceRole::Content)
        .rounded(Shape::lg())
        .flex()
        .flex_col()
        .overflow_hidden()
        .child(render_table_header(id_prefix, columns, sort, sort_cb))
        .children(rows.iter().enumerate().map(|(row_idx, cells)| {
            render_table_row(
                id_prefix,
                row_idx,
                columns,
                cells,
                selected == Some(row_idx),
                select_cb.clone(),
            )
        }))
}

/// Virtualized data table with sticky column headers, on-demand row synthesis,
/// and a synchronized vertical scrollbar for large datasets.
#[allow(clippy::too_many_arguments)]
pub fn virtual_data_table<V: 'static>(
    id: &'static str,
    columns: Vec<TableColumn>,
    row_count: usize,
    row_cells: impl Fn(usize) -> Vec<SharedString> + 'static,
    selected: Option<usize>,
    sort: Option<(usize, SortOrder)>,
    scroll: UniformListScrollHandle,
    scrollbar_state: ScrollbarState,
    on_sort: impl Fn(usize, &mut Window, &mut App) + 'static,
    on_select: impl Fn(usize, &mut Window, &mut App) + 'static,
    cx: &mut Context<V>,
) -> Div {
    let sort_cb: IndexCallback = Rc::new(on_sort);
    let select_cb: IndexCallback = Rc::new(on_select);
    let header = render_table_header(id, &columns, sort, sort_cb);
    let cols = Rc::new(columns);
    let cells_fn = Rc::new(row_cells);

    let list = virtual_list(id, row_count, &scroll, move |row_idx, _, _| {
        let cells = cells_fn(row_idx);
        render_table_row(
            id,
            row_idx,
            &cols,
            &cells,
            selected == Some(row_idx),
            select_cb.clone(),
        )
    });

    apply_surface(div(), SurfaceRole::Content)
        .rounded(Shape::lg())
        .size_full()
        .flex()
        .flex_col()
        .overflow_hidden()
        .child(header)
        .child(
            div()
                .flex_1()
                .min_h(px(0.))
                .w_full()
                .flex()
                .child(div().flex_1().min_w(px(0.)).h_full().child(list))
                .child(render_scrollbar(
                    "virtual-table-scrollbar",
                    scroll,
                    scrollbar_state,
                    cx,
                )),
        )
}

/// Virtualized tree container pairing `interaction::virtual_list` with a
/// synchronized vertical scrollbar over flattened visible tree rows.
pub fn virtual_tree<V: 'static, R: IntoElement + 'static>(
    id: &'static str,
    row_count: usize,
    scroll: UniformListScrollHandle,
    scrollbar_state: ScrollbarState,
    render_row: impl Fn(usize, &mut Window, &mut App) -> R + 'static,
    cx: &mut Context<V>,
) -> Div {
    let list = virtual_list(id, row_count, &scroll, render_row);
    apply_surface(div(), SurfaceRole::Content)
        .rounded(Shape::lg())
        .size_full()
        .flex()
        .overflow_hidden()
        .child(div().flex_1().min_w(px(0.)).h_full().child(list))
        .child(render_scrollbar(
            "virtual-tree-scrollbar",
            scroll,
            scrollbar_state,
            cx,
        ))
}

/// Responsive wrapping grid container for cards, thumbnails, or presets.
/// Best suited for compact collections; use [`virtual_grid`] for large grids.
pub fn grid_view(gap: gpui::Pixels, items: impl IntoIterator<Item = impl IntoElement>) -> Div {
    div().flex().flex_wrap().gap(gap).children(items)
}

/// Virtualized multi-column grid grouping items into uniform virtual rows with
/// a synchronized vertical scrollbar.
#[allow(clippy::too_many_arguments)]
pub fn virtual_grid<V: 'static, R: IntoElement + 'static>(
    id: &'static str,
    item_count: usize,
    columns: usize,
    gap: gpui::Pixels,
    scroll: UniformListScrollHandle,
    scrollbar_state: ScrollbarState,
    render_item: impl Fn(usize, &mut Window, &mut App) -> R + 'static,
    cx: &mut Context<V>,
) -> Div {
    let cols = columns.max(1);
    let rows = grid_row_count(item_count, cols);
    let render_item = Rc::new(render_item);

    let list = virtual_list(id, rows, &scroll, move |row_idx, w, cx| {
        let start = row_idx * cols;
        let end = (start + cols).min(item_count);
        let missing = cols.saturating_sub(end - start);
        div()
            .w_full()
            .flex()
            .items_stretch()
            .gap(gap)
            .pb(gap)
            .children(
                (start..end).map(|idx| div().flex_1().min_w(px(0.)).child(render_item(idx, w, cx))),
            )
            .children((0..missing).map(|_| div().flex_1().min_w(px(0.))))
    });

    apply_surface(div(), SurfaceRole::Content)
        .rounded(Shape::lg())
        .size_full()
        .flex()
        .overflow_hidden()
        .child(div().flex_1().min_w(px(0.)).h_full().p(gap).child(list))
        .child(render_scrollbar(
            "virtual-grid-scrollbar",
            scroll,
            scrollbar_state,
            cx,
        ))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn virtualization_threshold_and_grid_row_math_are_consistent() {
        assert!(!should_virtualize(0));
        assert!(!should_virtualize(VIRTUALIZE_THRESHOLD));
        assert!(should_virtualize(VIRTUALIZE_THRESHOLD + 1));

        assert_eq!(grid_row_count(0, 4), 0);
        assert_eq!(grid_row_count(1, 4), 1);
        assert_eq!(grid_row_count(8, 4), 2);
        assert_eq!(grid_row_count(9, 4), 3);
        assert_eq!(grid_row_count(10, 0), 10);
    }
}
