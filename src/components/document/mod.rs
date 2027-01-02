//! Native bounded multiline editor backed by bd-editor, not a second document engine.
use bd_editor::document::bindings::{Bindings, Command, Keymap};
use bd_editor::document::{Error, Selection, Snapshot, session::Session};
use gpui::{App, ClipboardItem, Context, FocusHandle, Focusable, KeyDownEvent, Window};
use std::{collections::BTreeMap, ops::Range};

mod code;
mod native;
mod paint;
pub use code::{CodePresentation, SyntaxLine};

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
    a11y_map: crate::primitives::a11y_text::SharedMap,
    code: Option<CodePresentation>,
    bindings: Bindings,
}
impl DocumentField {
    /// Open a bounded text snapshot with a native focus target.
    pub fn try_new(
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
            a11y_map: crate::primitives::a11y_text::map(),
            code: None,
            bindings: Bindings::new(Keymap::Code),
        })
    }
    /// Immutable committed snapshot; the host explicitly saves it if requested.
    pub fn snapshot(&self) -> Snapshot {
        self.session.committed()
    }
    /// Current committed selection. Positions are UTF-8 byte offsets.
    pub fn selection(&self) -> Selection {
        self.session.selection()
    }
    /// Source byte anchoring the viewport or the caret while following edits.
    pub fn viewport_anchor(&self) -> usize {
        let snap = self.snapshot();
        if self.follow {
            self.selection().head
        } else {
            snap.offset(self.first.min(snap.lines().saturating_sub(1)))
                .unwrap_or(0)
        }
    }
    /// Scroll to a logical line without changing the selection or document.
    pub fn scroll_to_line(&mut self, line: usize, cx: &mut Context<Self>) {
        let first = line.min(self.snapshot().lines().saturating_sub(1));
        if self.first != first || self.follow {
            self.first = first;
            self.follow = false;
            self.geometry = None;
            cx.notify();
        }
    }
    /// Safely select an exact range from a current snapshot; do not split graphemes.
    pub fn select_range(
        &mut self,
        revision: u64,
        range: Range<usize>,
        w: &mut Window,
        cx: &mut Context<Self>,
    ) -> Result<(), Error> {
        let snap = self.snapshot();
        if snap.revision() != revision || self.session.marked().is_some() {
            return Err(Error::Conflict);
        }
        if range.start > range.end
            || range.end > snap.bytes()
            || snap.snap(range.start, bd_editor::buffer::Bias::Left) != range.start
            || snap.snap(range.end, bd_editor::buffer::Bias::Right) != range.end
        {
            return Err(Error::Range);
        }
        self.session.select(Selection {
            anchor: range.start,
            head: range.end,
        });
        self.moved(w, cx);
        Ok(())
    }
    /// Apply a reviewed replacement only to a current committed snapshot.
    pub fn replace_range(
        &mut self,
        revision: u64,
        range: Range<usize>,
        text: &str,
        w: &mut Window,
        cx: &mut Context<Self>,
    ) -> Result<(), Error> {
        self.select_range(revision, range.clone(), w, cx)?;
        let result = self.session.replace(Some(range), text);
        self.changed(result, w, cx);
        result
    }
    /// Optional code presentation. All other DocumentField consumers keep their existing appearance.
    pub fn set_code_presentation(
        &mut self,
        presentation: CodePresentation,
        cx: &mut Context<Self>,
    ) {
        self.code = Some(presentation);
        self.geometry = None;
        cx.notify();
    }
    /// One-based line gutter roles, supplied by the host for the current snapshot.
    pub fn set_gutter_markers(
        &mut self,
        markers: BTreeMap<usize, crate::Role>,
        cx: &mut Context<Self>,
    ) {
        if let Some(code) = &mut self.code {
            code.markers = markers;
            cx.notify();
        }
    }
    /// Switch editing maps explicitly, cancelling any uncommitted composition.
    pub fn set_keymap(&mut self, map: Keymap, w: &mut Window, cx: &mut Context<Self>) {
        self.session.cancel_mark();
        self.bindings = Bindings::new(map);
        self.changed(Ok(()), w, cx);
    }
    /// Label for the current shared document keymap state.
    pub fn mode_label(&self) -> &'static str {
        self.bindings.label()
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
        if event.prefer_character_input && self.bindings.typing() {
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
        // Modal editing delegates motions and operators to the shared document bindings.
        // Ordinary host Ctrl/Alt shortcuts still propagate.
        let modal_key = if m.secondary(cx) && !m.alt && key.key == "r" && !self.bindings.typing() {
            Some("ctrl-r")
        } else if !(m.control || m.alt || m.platform || m.function) {
            Some(
                key.key_char
                    .as_deref()
                    .filter(|s| {
                        !s.is_empty() && s.chars().count() == 1 && !s.chars().any(char::is_control)
                    })
                    .unwrap_or(key.key.as_str()),
            )
        } else {
            None
        };
        if let Some(k) = modal_key {
            let command = self.bindings.press(k, &snap, &mut sel);
            if command != Command::Native {
                self.session.select(sel);
                match command {
                    Command::Copy | Command::Cut => {
                        if !sel.range().is_empty()
                            && let Some(text) = snap.read(sel.range())
                        {
                            cx.write_to_clipboard(ClipboardItem::new_string(text));
                            if command == Command::Cut {
                                let r = self.session.replace(None, "");
                                self.changed(r, w, cx);
                            }
                        }
                    }
                    Command::Paste => {
                        if let Some(text) = cx.read_from_clipboard().and_then(|i| i.text()) {
                            let r = self.session.replace(None, &text);
                            self.changed(r, w, cx);
                        }
                    }
                    Command::Undo | Command::Redo => {
                        self.session.history(command == Command::Redo);
                        self.changed(Ok(()), w, cx);
                    }
                    _ => {}
                }
                self.moved(w, cx);
                w.prevent_default();
                cx.stop_propagation();
                return;
            }
        }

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
