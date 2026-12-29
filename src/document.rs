//! Native bounded multiline editor backed by bd-editor, not a second document engine.
use bd_editor::document::{Error, Selection, Snapshot, session::Session};
use gpui::{App, ClipboardItem, Context, FocusHandle, Focusable, KeyDownEvent, Window};

mod native;
mod paint;

/// A local editable document surface. The host owns file reads, saving, and
/// collaboration. Native composition stays outside the committed undo history.
pub struct DocumentField {
    session: Session,
    focus: FocusHandle,
    label: gpui::SharedString,
    first: usize,
    follow: bool,
    dragging: bool,
    geometry: Option<paint::Geometry>,
    error: Option<Error>,
    blur: Option<gpui::Subscription>,
    a11y_map: crate::a11y_text::SharedMap,
}
impl DocumentField {
    /// Open a bounded text snapshot with a native focus target.
    pub fn new(
        label: impl Into<gpui::SharedString>,
        text: &str,
        limit: usize,
        cx: &mut Context<Self>,
    ) -> Result<Self, Error> {
        Ok(Self {
            session: Session::new(text, limit)?,
            focus: cx.focus_handle().tab_stop(true),
            label: label.into(),
            first: 0,
            follow: true,
            dragging: false,
            geometry: None,
            error: None,
            blur: None,
            a11y_map: crate::a11y_text::map(),
        })
    }
    /// Immutable committed snapshot; the host explicitly saves it if requested.
    pub fn snapshot(&self) -> Snapshot {
        self.session.committed()
    }
    /// Most recent input error, if any.
    pub fn error(&self) -> Option<Error> {
        self.error
    }
    fn changed(&mut self, result: Result<(), Error>, w: &mut Window, cx: &mut Context<Self>) {
        self.error = result.err();
        self.follow = true;
        self.geometry = None;
        w.notify_text_input_changed(&self.focus);
        cx.notify();
    }
    fn moved(&mut self, w: &mut Window, cx: &mut Context<Self>) {
        self.follow = true;
        w.notify_text_selection_changed(&self.focus);
        cx.notify();
    }
    fn key_down(&mut self, event: &KeyDownEvent, w: &mut Window, cx: &mut Context<Self>) {
        let key = &event.keystroke;
        let m = &key.modifiers;
        // AltGr and platform-composed character input are native text events,
        // never Ctrl/Alt shortcuts.
        if event.prefer_character_input {
            return;
        }
        if self.session.marked().is_some() {
            if key.key == "escape" {
                self.session.cancel_mark();
                self.changed(Ok(()), w, cx);
                w.prevent_default();
                cx.stop_propagation();
            } else if matches!(
                key.key.as_str(),
                "tab" | "enter" | "up" | "down" | "left" | "right"
            ) {
                // Keep candidate navigation/confirmation out of host tab or
                // action handlers. Do not prevent the native IME's processing.
                cx.stop_propagation();
            }
            return;
        }
        let snap = self.snapshot();
        let mut sel = self.session.selection();
        if m.secondary(cx) && !m.alt {
            match key.key.as_str() {
                "a" => self.session.select(Selection {
                    anchor: 0,
                    head: snap.bytes(),
                }),
                "c" | "x" => {
                    if !sel.range().is_empty()
                        && let Some(text) = snap.read(sel.range())
                    {
                        cx.write_to_clipboard(ClipboardItem::new_string(text));
                        if key.key == "x" {
                            let r = self.session.replace(None, "");
                            self.changed(r, w, cx);
                        }
                    }
                }
                "v" => {
                    if let Some(text) = cx.read_from_clipboard().and_then(|i| i.text()) {
                        let r = self.session.replace(None, &text);
                        self.changed(r, w, cx);
                    }
                }
                "z" | "y" => {
                    self.session.history(key.key == "y" || m.shift);
                    self.changed(Ok(()), w, cx);
                }
                _ => return,
            }
        } else if !(m.control || m.alt || m.platform || m.function) {
            let (line, column) = snap.position(sel.head).unwrap_or((0, 0));
            let target = match key.key.as_str() {
                "left" | "right" => Some(if !m.shift && !sel.range().is_empty() {
                    if key.key == "left" {
                        sel.range().start
                    } else {
                        sel.range().end
                    }
                } else {
                    snap.step(sel.head, key.key == "left")
                }),
                "up" | "down" => {
                    let next = if key.key == "up" {
                        line.saturating_sub(1)
                    } else {
                        (line + 1).min(snap.lines() - 1)
                    };
                    snap.at_column(next, snap.column(sel.head, 4).unwrap_or(column), 4)
                }
                "home" => snap.offset(line),
                "end" => snap
                    .offset(line)
                    .zip(snap.line(line))
                    .map(|(i, s)| i + s.len()),
                "backspace" | "delete" => {
                    if sel.range().is_empty() {
                        sel.move_to(snap.step(sel.head, key.key == "backspace"), true);
                        self.session.select(sel);
                    }
                    let r = self.session.replace(None, "");
                    self.changed(r, w, cx);
                    None
                }
                "enter" => {
                    let r = self.session.replace(None, "\n");
                    self.changed(r, w, cx);
                    None
                }
                _ => return,
            };
            if let Some(target) = target {
                sel.move_to(target, m.shift);
                self.session.select(sel);
            }
        } else {
            return;
        }
        self.moved(w, cx);
        w.prevent_default();
        cx.stop_propagation();
    }
}
impl Focusable for DocumentField {
    fn focus_handle(&self, _: &App) -> FocusHandle {
        self.focus.clone()
    }
}
