//! Shape and paint one clipped line; cache geometry for pointer and IME queries.
use super::{FieldGeometry, TextField};
use crate::{Role, TypeScale, color};
use gpui::{
    Bounds, Context, CursorStyle, ElementInputHandler, MouseButton, SharedString, TextAlign,
    TextRun, Window, canvas, div, fill, point, prelude::*, px, size,
};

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
            .rounded_md()
            .bg(color(Role::Raised))
            .border_1()
            .border_color(color(if self.error.is_some() {
                Role::Error
            } else {
                Role::Border
            }))
            .text_size(TypeScale::base())
            .line_height(crate::scale_font(px(22.)))
            .overflow_hidden()
            .child(field)
    }
}
