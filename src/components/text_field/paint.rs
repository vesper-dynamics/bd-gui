//! Shape and paint one clipped line; cache geometry for pointer and IME queries.
use super::{FieldGeometry, TextField};
use crate::{Role, TypeScale, color, primitives::a11y_text};
use accesskit::{ActionData, Rect};
use gpui::{
    Bounds, Context, CursorStyle, ElementInputHandler, MouseButton, SharedString, TextAlign,
    TextRun, Window, canvas, div, fill, point, prelude::*, px, size,
};
use std::{cell::RefCell, rc::Rc};

impl gpui::Render for TextField {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        if self.blur.is_none() {
            self.blur = Some(cx.on_blur(&self.focus, window, |field, window, cx| {
                field.dragging = false;
                if field.is_composing() {
                    field.buffer.cancel_mark();
                    field.changed(Ok(()), window, cx);
                }
            }));
        }
        let entity = cx.entity();
        let paint = entity.clone();
        let selection_entity = entity.clone();
        let value_entity = entity.clone();
        let a11y_map = self.a11y_map.clone();
        let anchor = self.buffer.anchor();
        let caret = self.buffer.caret();
        let spec = Rc::new(RefCell::new(a11y_text::RunSpec::new(
            0,
            self.buffer.display().to_owned(),
        )));
        let measured = spec.clone();
        let field = canvas(
            move |bounds, window, cx| {
                let field = entity.read(cx);
                let text = field.buffer.display().to_owned();
                let content: SharedString = if text.is_empty() {
                    field.placeholder.clone()
                } else {
                    text.clone().into()
                };
                let style = window.text_style();
                let run = TextRun {
                    len: content.len(),
                    font: style.font(),
                    color: color(if text.is_empty() {
                        Role::Muted
                    } else {
                        Role::Body
                    }),
                    background_color: None,
                    underline: None,
                    strikethrough: None,
                };
                let line =
                    window
                        .text_system()
                        .shape_line(content, TypeScale::base(), &[run], None);
                let scroll = (line.x_for_index(field.buffer.caret()) - bounds.size.width + px(4.))
                    .max(px(0.));
                if window.is_a11y_active() {
                    let factor = window.scale_factor();
                    let x = f32::from(bounds.left() - scroll) * factor;
                    let y = f32::from(bounds.top()) * factor;
                    let mut spec = measured.borrow_mut();
                    let advances = a11y_text::boundaries(&text)
                        .into_iter()
                        .map(|i| f32::from(line.x_for_index(i)) * factor)
                        .collect::<Vec<_>>();
                    spec.bounds = Some(Rect {
                        x0: f64::from(x),
                        y0: f64::from(y),
                        x1: f64::from(
                            x + if text.is_empty() {
                                0.
                            } else {
                                f32::from(line.width) * factor
                            },
                        ),
                        y1: f64::from(y + f32::from(bounds.size.height) * factor),
                    });
                    spec.advances = Some(advances);
                }
                FieldGeometry {
                    line,
                    text,
                    bounds,
                    scroll,
                }
            },
            move |bounds, geometry, window, cx| {
                let model = paint.read(cx);
                let focus = model.focus.clone();
                let focused = focus.is_focused(window);
                let range = model.buffer.selection();
                let caret = model.buffer.caret();
                let marked = model.buffer.marked();
                if focused {
                    window.handle_input(
                        &focus,
                        ElementInputHandler::new(bounds, paint.clone()),
                        cx,
                    );
                }
                let origin = point(bounds.left() - geometry.scroll, bounds.top());
                let x = |i| origin.x + geometry.line.x_for_index(i);
                if focused && !range.is_empty() {
                    let (a, b) = (x(range.start), x(range.end));
                    window.paint_quad(fill(
                        Bounds::from_corners(
                            point(a.min(b), bounds.top()),
                            point(a.max(b), bounds.bottom()),
                        ),
                        color(Role::Focus),
                    ));
                }
                let _ = geometry.line.paint(
                    origin,
                    window.line_height(),
                    TextAlign::Left,
                    None,
                    window,
                    cx,
                );
                if let Some(range) = marked {
                    let (a, b) = (x(range.start), x(range.end));
                    window.paint_quad(fill(
                        Bounds::new(
                            point(a.min(b), bounds.bottom() - px(2.)),
                            size((a - b).abs(), px(1.)),
                        ),
                        color(Role::Accent),
                    ));
                }
                if focused && range.is_empty() {
                    window.paint_quad(fill(
                        Bounds::new(
                            point(x(caret), bounds.top()),
                            size(px(1.), bounds.size.height),
                        ),
                        color(Role::Caret),
                    ));
                }
                paint.update(cx, |field, _| field.geometry = Some(geometry));
            },
        )
        .w_full()
        .h(crate::scale_font(px(22.)));
        div()
            .id("text-field")
            .role(gpui::Role::TextInput)
            .aria_label(self.label.clone())
            .aria_value(self.buffer.display().to_owned())
            .aria_placeholder(self.placeholder.clone())
            .aria_description(match self.error {
                Some(crate::TextError::Multiline) => "Input rejected: single-line text only.",
                Some(crate::TextError::TooLong) => "Input rejected: text limit exceeded.",
                Some(crate::TextError::CompositionConflict) => {
                    "Input rejected: conflicting native composition."
                }
                None => "Editable single-line text",
            })
            .a11y_synthetic_children(move |builder| {
                a11y_text::publish(
                    builder,
                    &a11y_map,
                    vec![spec.borrow().clone()],
                    anchor,
                    caret,
                )
            })
            .on_a11y_action(
                gpui::AccessibleAction::SetTextSelection,
                move |data, w, app| {
                    if let Some(ActionData::SetTextSelection(selection)) = data {
                        selection_entity.update(app, |field, cx| {
                            let offsets = field.a11y_map.borrow().resolve(selection, |range| {
                                field.buffer.display().get(range).map(str::to_owned)
                            });
                            if let Some((anchor, head)) = offsets {
                                field.buffer.select(anchor, head);
                                field.selection_changed(w, cx);
                            }
                        });
                    }
                },
            )
            .on_a11y_action(gpui::AccessibleAction::SetValue, move |data, w, app| {
                if let Some(ActionData::Value(value)) = data {
                    value_entity.update(app, |field, cx| {
                        let result = field.buffer.set_text(value.as_ref());
                        field.changed(result, w, cx);
                    });
                }
            })
            .track_focus(&self.focus)
            .tab_index(0)
            .cursor(CursorStyle::IBeam)
            .focus_visible(|style| style.border_color(color(Role::Accent)))
            .on_key_down(cx.listener(Self::key_down))
            .on_mouse_down(MouseButton::Left, cx.listener(Self::clicked))
            .on_mouse_move(cx.listener(Self::dragged))
            .on_mouse_up(
                MouseButton::Left,
                cx.listener(|field, _, _, _| field.dragging = false),
            )
            .on_mouse_up_out(
                MouseButton::Left,
                cx.listener(|field, _, _, _| field.dragging = false),
            )
            .w_full()
            .min_w(px(80.))
            .px_2()
            .py_1()
            .rounded_lg()
            .bg(color(Role::Raised))
            .border_1()
            .border_color(if self.error.is_some() {
                color(Role::Error)
            } else {
                color(Role::Border).opacity(0.52)
            })
            .text_size(TypeScale::base())
            .line_height(crate::scale_font(px(22.)))
            .overflow_hidden()
            .child(field)
    }
}
