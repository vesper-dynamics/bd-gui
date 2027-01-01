//! Shape only visible logical lines. Byte-to-pixel stops drive native range
//! geometry and pointer selection; the editor model retains all text.
use super::DocumentField;
use crate::{Role, TypeScale, color, primitives::a11y_text};
use accesskit::{ActionData, Rect};
use bd_editor::document::{Selection, Snapshot};
use gpui::{
    Bounds, ContentMask, Context, CursorStyle, ElementInputHandler, MouseButton, Pixels, Point,
    ScrollDelta, ShapedLine, TextAlign, TextRun, Window, canvas, div, fill, point, prelude::*, px,
    size,
};
use std::ops::Range;
use std::{cell::RefCell, rc::Rc};
use unicode_segmentation::UnicodeSegmentation;

struct Row {
    start: usize,
    end: usize,
    line: ShapedLine,
    number: Option<ShapedLine>,
    marker: Option<Role>,
    stops: Vec<(usize, Pixels)>,
    y: Pixels,
}
impl Row {
    fn x(&self, at: usize) -> Pixels {
        let index = self.stops.partition_point(|(i, _)| *i < at);
        self.stops.get(index).map_or(self.line.width, |s| s.1)
    }
}
pub(super) struct Geometry {
    rows: Vec<Row>,
    bounds: Bounds<Pixels>,
    first: usize,
    scroll: Pixels,
    line_height: Pixels,
}
impl Geometry {
    pub(super) fn hit(&self, at: Point<Pixels>) -> Option<usize> {
        let i = ((at.y - self.bounds.top()) / self.line_height).max(0.) as usize;
        let row = self.rows.get(i.min(self.rows.len().saturating_sub(1)))?;
        let x = at.x - self.bounds.left() + self.scroll;
        row.stops
            .iter()
            .min_by(|a, b| {
                (a.1 - x)
                    .abs()
                    .partial_cmp(&(b.1 - x).abs())
                    .unwrap_or(std::cmp::Ordering::Equal)
            })
            .map(|s| s.0)
    }
    pub(super) fn bounds(&self, range: Range<usize>) -> Vec<Bounds<Pixels>> {
        self.rows
            .iter()
            .filter_map(|row| {
                if range.end < row.start || range.start > row.end {
                    return None;
                }
                let start = row.x(range.start.max(row.start));
                let end = row.x(range.end.min(row.end));
                let x = self.bounds.left() - self.scroll;
                Some(Bounds::new(
                    point(x + start.min(end), row.y),
                    size((start - end).abs().max(px(1.)), self.line_height),
                ))
            })
            .collect()
    }
}

// Accessibility text is bounded around the caret for very large documents.
// Typical notes/documents expose all logical lines, not just the viewport.
fn excerpt(snapshot: &Snapshot, head: usize) -> (usize, String, bool) {
    if snapshot.bytes() <= a11y_text::EXCERPT_BYTES && snapshot.lines() <= a11y_text::EXCERPT_LINES
    {
        return (
            0,
            snapshot.read(0..snapshot.bytes()).unwrap_or_default(),
            false,
        );
    }
    let (line, _) = snapshot.position(head).unwrap_or((0, 0));
    let first = line.saturating_sub(256);
    let last = first
        .saturating_add(a11y_text::EXCERPT_LINES - 1)
        .min(snapshot.lines());
    let mut start = snapshot
        .offset(first)
        .unwrap_or(0)
        .max(head.saturating_sub(a11y_text::EXCERPT_BYTES / 2));
    let mut end = snapshot
        .offset(last)
        .unwrap_or(snapshot.bytes())
        .min(start.saturating_add(a11y_text::EXCERPT_BYTES));
    // Clamp to scalar boundaries without copying an arbitrarily long row.
    while start < end && snapshot.position(start).is_none() {
        start += 1;
    }
    while end > start && snapshot.position(end).is_none() {
        end -= 1;
    }
    (start, snapshot.read(start..end).unwrap_or_default(), true)
}

impl gpui::Render for DocumentField {
    fn render(&mut self, w: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        if self.blur.is_none() {
            self.blur = Some(cx.on_blur(&self.focus, w, |this, w, cx| {
                this.dragging = false;
                if this.session.marked().is_some() {
                    this.session.cancel_mark();
                    this.changed(Ok(()), w, cx);
                }
            }));
        }
        let entity = cx.entity();
        let paint = entity.clone();
        let selection_entity = entity.clone();
        let map = self.a11y_map.clone();
        let selection = self.session.selection();
        let (start, accessible_text, clipped) = if w.is_a11y_active() {
            excerpt(&self.session.display(), selection.head)
        } else {
            (0, String::new(), false)
        };
        let specs = Rc::new(RefCell::new(a11y_text::lines(
            start,
            accessible_text.clone(),
        )));
        let measured = specs.clone();
        let view = canvas(
            move |bounds, w, cx| {
                let this = entity.read(cx);
                let snap = this.session.display();
                let selection = this.session.selection();
                let line_height = crate::scale_font(px(22.));
                let visible = ((bounds.size.height / line_height).ceil() as usize).max(1);
                let caret = snap.position(selection.head).map_or(0, |p| p.0);
                let mut first = this.first.min(snap.lines().saturating_sub(visible));
                if this.follow {
                    if caret < first {
                        first = caret;
                    } else if caret >= first.saturating_add(visible) {
                        first = caret + 1 - visible;
                    }
                }
                let gutter = this
                    .code
                    .as_ref()
                    .filter(|c| c.line_numbers)
                    .map_or(px(0.), |_| {
                        crate::scale_font(px(
                            14. + (snap.lines().to_string().len().max(3) as f32) * 9.
                        ))
                    });
                let gutter = gutter.min(bounds.size.width / 2.);
                let bounds = Bounds::new(
                    point(bounds.left() + gutter, bounds.top()),
                    size((bounds.size.width - gutter).max(px(1.)), bounds.size.height),
                );
                let mut rows = Vec::new();
                let mut scroll = px(0.);
                for i in first..snap.lines().min(first.saturating_add(visible)) {
                    let text = snap.line(i).unwrap_or_default();
                    let start = snap.offset(i).unwrap_or(0);
                    let mut display = String::new();
                    let mut map = Vec::new();
                    let mut col = 0usize;
                    // Bound expensive lexical work on pathological long lines.
                    let mut source_roles = if text.len() <= 32768 {
                        this.code
                            .as_ref()
                            .and_then(|c| c.syntax)
                            .map_or_else(Vec::new, |classify| classify(text))
                    } else {
                        Vec::new()
                    };
                    source_roles.retain(|(r, _)| {
                        r.start < r.end
                            && r.end <= text.len()
                            && text.is_char_boundary(r.start)
                            && text.is_char_boundary(r.end)
                    });
                    source_roles.sort_unstable_by_key(|(r, _)| r.start);
                    let font = w.text_style().font();
                    let mut runs: Vec<TextRun> = Vec::new();
                    let default_role = if this.code.is_some() {
                        Role::Code
                    } else {
                        Role::Body
                    };
                    let default_ink = color(default_role);
                    for (at, g) in text.grapheme_indices(true) {
                        let before = display.len();
                        map.push((start + at, before));
                        if g == "\t" {
                            let n = 4 - col % 4;
                            display.extend(std::iter::repeat_n(' ', n));
                            col += n;
                        } else {
                            display.push_str(g);
                            col += unicode_width::UnicodeWidthStr::width(g).max(1);
                        }
                        let index = source_roles.partition_point(|(range, _)| range.start <= at);
                        let ink = index
                            .checked_sub(1)
                            .and_then(|i| source_roles.get(i))
                            .filter(|(range, _)| range.end >= at + g.len())
                            .map_or(default_ink, |(_, role)| color(*role));
                        if let Some(last) = runs.last_mut().filter(|last| last.color == ink) {
                            last.len += display.len() - before;
                        } else {
                            runs.push(TextRun {
                                len: display.len() - before,
                                font: font.clone(),
                                color: ink,
                                background_color: None,
                                underline: None,
                                strikethrough: None,
                            });
                        }
                    }
                    map.push((start + text.len(), display.len()));
                    if runs.is_empty() {
                        runs.push(TextRun {
                            len: 0,
                            font: font.clone(),
                            color: color(default_role),
                            background_color: None,
                            underline: None,
                            strikethrough: None,
                        });
                    }
                    let number = if gutter > px(0.) {
                        let label = (i + 1).to_string();
                        let run = TextRun {
                            len: label.len(),
                            font: font.clone(),
                            color: color(Role::Gutter),
                            background_color: None,
                            underline: None,
                            strikethrough: None,
                        };
                        Some(w.text_system().shape_line(
                            label.into(),
                            TypeScale::base(),
                            &[run],
                            None,
                        ))
                    } else {
                        None
                    };
                    let marker = this
                        .code
                        .as_ref()
                        .and_then(|c| c.markers.get(&(i + 1)))
                        .copied();
                    let line =
                        w.text_system()
                            .shape_line(display.into(), TypeScale::base(), &runs, None);
                    let stops = map
                        .into_iter()
                        .map(|(at, index)| (at, line.x_for_index(index)))
                        .collect();
                    let row = Row {
                        start,
                        end: start + text.len(),
                        line,
                        number,
                        marker,
                        stops,
                        y: bounds.top() + line_height * (i - first) as f32,
                    };
                    if i == caret {
                        scroll = (row.x(selection.head) - bounds.size.width + px(5.)).max(px(0.));
                    }
                    rows.push(row);
                }
                if w.is_a11y_active() {
                    let factor = w.scale_factor();
                    for spec in measured.borrow_mut().iter_mut() {
                        let end = spec.start + spec.text.trim_end_matches('\n').len();
                        if let Some(row) = rows.iter().find(|row| {
                            spec.start >= row.start && spec.start <= row.end && end <= row.end
                        }) {
                            let xs = a11y_text::boundaries(&spec.text)
                                .into_iter()
                                .map(|i| f32::from(row.x((spec.start + i).min(row.end))) * factor)
                                .collect::<Vec<_>>();
                            let min = xs.iter().copied().fold(f32::INFINITY, f32::min);
                            let max = xs.iter().copied().fold(f32::NEG_INFINITY, f32::max);
                            let x = f32::from(bounds.left() - scroll) * factor;
                            let y = f32::from(row.y) * factor;
                            spec.bounds = Some(Rect {
                                x0: f64::from(x + min),
                                x1: f64::from(x + max),
                                y0: f64::from(y),
                                y1: f64::from(y + f32::from(line_height) * factor),
                            });
                            spec.advances = Some(xs);
                        }
                    }
                }
                Geometry {
                    rows,
                    bounds,
                    first,
                    scroll,
                    line_height,
                }
            },
            move |bounds, g, w, cx| {
                let this = paint.read(cx);
                let focus = this.focus.clone();
                let focused = focus.is_focused(w);
                let selection = this.session.selection().range();
                let marked = this.session.marked();
                if focused {
                    if this.bindings.typing() {
                        w.handle_input(
                            &focus,
                            ElementInputHandler::new(g.bounds, paint.clone()),
                            cx,
                        );
                    }
                    w.with_content_mask(Some(ContentMask { bounds: g.bounds }), |w| {
                        for b in g.bounds(selection.clone()) {
                            w.paint_quad(fill(
                                b,
                                color(if selection.is_empty() {
                                    Role::Caret
                                } else {
                                    Role::Focus
                                }),
                            ));
                        }
                    });
                }
                for row in &g.rows {
                    if let Some(number) = &row.number {
                        if let Some(role) = row.marker {
                            w.paint_quad(fill(
                                Bounds::new(
                                    point(bounds.left(), row.y),
                                    size(px(3.), g.line_height),
                                ),
                                color(role),
                            ));
                        }
                        let _ = number.paint(
                            point(g.bounds.left() - number.width - px(7.), row.y),
                            g.line_height,
                            TextAlign::Left,
                            None,
                            w,
                            cx,
                        );
                    }
                    w.with_content_mask(Some(ContentMask { bounds: g.bounds }), |w| {
                        let _ = row.line.paint(
                            point(g.bounds.left() - g.scroll, row.y),
                            g.line_height,
                            TextAlign::Left,
                            None,
                            w,
                            cx,
                        );
                    });
                }
                if let Some(mark) = marked {
                    for b in g.bounds(mark) {
                        w.paint_quad(fill(
                            Bounds::new(
                                point(b.left(), b.bottom() - px(2.)),
                                size(b.size.width, px(1.)),
                            ),
                            color(Role::Accent),
                        ));
                    }
                }
                paint.update(cx, |this, _| {
                    this.first = g.first;
                    this.geometry = Some(g);
                });
            },
        )
        .size_full();
        div()
            .id("document-field")
            .role(gpui::Role::MultilineTextInput)
            .aria_label(self.label.clone())
            .aria_value(accessible_text)
            .aria_description(if clipped {"Bounded document excerpt around the caret. Move using keyboard navigation to explore further text."} else {"Editable multiline document"})
            .a11y_synthetic_children(move |builder|a11y_text::publish(builder,&map,std::mem::take(&mut *specs.borrow_mut()),selection.anchor,selection.head))
            .on_a11y_action(gpui::AccessibleAction::SetTextSelection,move |data,w,app|{
                if let Some(ActionData::SetTextSelection(selection))=data {
                    selection_entity.update(app,|field,cx|{
                        let snapshot=field.session.display();
                        let offsets=field.a11y_map.borrow().resolve(selection,|range|snapshot.read(range));
                        if let Some((anchor,head))=offsets{
                            field.session.select(Selection{anchor,head});
                            field.moved(w,cx);
                        }
                    });
                }
            })
            .track_focus(&self.focus)
            .tab_index(0)
            .cursor(CursorStyle::IBeam)
            .when(self.code.is_some(),|d|d.font_family("Noto Sans Mono"))
            .size_full()
            .min_h(px(88.))
            .p_2()
            .bg(color(Role::Raised))
            .border_1()
            .rounded_lg()
            .border_color(if self.error.is_some() {
                color(Role::Error)
            } else {
                color(Role::Border).opacity(0.38)
            })
            .focus_visible(|s| s.border_color(color(Role::Accent)))
            .overflow_hidden()
            .on_key_down(cx.listener(Self::key_down))
            .on_mouse_down(
                MouseButton::Left,
                cx.listener(|this, event: &gpui::MouseDownEvent, w, cx| {
                    this.focus.focus(w, cx);
                    if this.session.marked().is_some() {
                        this.session.cancel_mark();
                        this.geometry = None;
                        this.changed(Ok(()), w, cx);
                        return;
                    }
                    if let Some(at) = this.geometry.as_ref().and_then(|g| g.hit(event.position)) {
                        let anchor = if event.modifiers.shift {
                            this.session.selection().anchor
                        } else {
                            at
                        };
                        this.session.select(Selection { anchor, head: at });
                        this.dragging = true;
                        this.moved(w, cx);
                    }
                }),
            )
            .on_mouse_move(cx.listener(|this, event: &gpui::MouseMoveEvent, w, cx| {
                if this.dragging
                    && event.dragging()
                    && let Some(at) = this.geometry.as_ref().and_then(|g| g.hit(event.position))
                {
                    let anchor = this.session.selection().anchor;
                    this.session.select(Selection { anchor, head: at });
                    this.moved(w, cx);
                }
            }))
            .on_mouse_up(
                MouseButton::Left,
                cx.listener(|this, _, _, _| this.dragging = false),
            )
            .on_mouse_up_out(
                MouseButton::Left,
                cx.listener(|this, _, _, _| this.dragging = false),
            )
            .on_scroll(cx.listener(|this, e: &gpui::ScrollEvent, _, cx| {
                let lines = match e.delta {
                    ScrollDelta::Lines(p) => p.y,
                    ScrollDelta::Pixels(p) => {
                        p.y / this
                            .geometry
                            .as_ref()
                            .map_or_else(|| crate::scale_font(px(22.)), |g| g.line_height)
                    }
                };
                if lines.is_finite() {
                    this.first = this.first.saturating_add_signed(-lines.round() as isize);
                    this.follow = false;
                    this.geometry = None;
                    cx.notify();
                    cx.stop_propagation();
                }
            }))
            .child(view)
    }
}
