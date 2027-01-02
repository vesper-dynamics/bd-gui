//! Native single-line field adapter. Editing state is independent of GPUI;
//! keyboard, clipboard and IME events only change the local field.

use crate::{TextBuffer, TextError};
use gpui::{
    App, Bounds, ClipboardItem, Context, FocusHandle, Focusable, KeyDownEvent, MouseDownEvent,
    MouseMoveEvent, Pixels, Point, ShapedLine, SharedString, Window,
};
mod native;
mod paint;

/// Reusable local plain-text field. Hosts read committed text or observe
/// changes; input never submits a form, persists settings, or launches commands.
pub struct TextField {
    buffer: TextBuffer,
    label: SharedString,
    placeholder: SharedString,
    focus: FocusHandle,
    geometry: Option<FieldGeometry>,
    error: Option<TextError>,
    dragging: bool,
    blur: Option<gpui::Subscription>,
    a11y_map: crate::primitives::a11y_text::SharedMap,
}

struct FieldGeometry {
    line: ShapedLine,
    text: String,
    bounds: Bounds<Pixels>,
    scroll: Pixels,
}

impl TextField {
    /// Create a labelled field with explicit byte capacity and initial text.
    pub fn try_new(
        label: impl Into<SharedString>,
        placeholder: impl Into<SharedString>,
        initial: impl Into<String>,
        max_bytes: usize,
        cx: &mut Context<Self>,
    ) -> Result<Self, TextError> {
        Ok(Self {
            buffer: TextBuffer::try_new(initial, max_bytes)?,
            label: label.into(),
            placeholder: placeholder.into(),
            focus: cx.focus_handle().tab_stop(true).tab_index(0),
            geometry: None,
            error: None,
            dragging: false,
            blur: None,
            a11y_map: crate::primitives::a11y_text::map(),
        })
    }

    /// Current committed text, not temporary IME composition.
    pub fn text(&self) -> &str {
        self.buffer.committed()
    }

    /// Whether a native input method is composing temporary text.
    pub fn is_composing(&self) -> bool {
        self.buffer.marked().is_some()
    }

    /// Set committed text from a host action (for example, a folder picker).
    /// Does not persist or submit the value.
    pub fn set_text(
        &mut self,
        text: impl Into<String>,
        cx: &mut Context<Self>,
    ) -> Result<(), TextError> {
        self.buffer.set_text(text)?;
        self.geometry = None;
        self.error = None;
        cx.notify();
        Ok(())
    }

    /// Latest rejected input, if any.
    pub const fn error(&self) -> Option<TextError> {
        self.error
    }

    fn changed(
        &mut self,
        result: Result<(), TextError>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.error = result.err();
        self.geometry = None;
        window.notify_text_input_changed(&self.focus);
        cx.notify();
    }

    fn selection_changed(&self, window: &mut Window, cx: &mut Context<Self>) {
        window.notify_text_selection_changed(&self.focus);
        cx.notify();
    }

    fn key_down(&mut self, event: &KeyDownEvent, window: &mut Window, cx: &mut Context<Self>) {
        let key = &event.keystroke;
        let m = &key.modifiers;
        // AltGr and platform-composed character input are native text events,
        // never Ctrl/Alt shortcuts.
        if event.prefer_character_input {
            return;
        }
        if self.buffer.marked().is_some() {
            if key.key == "escape" {
                self.buffer.cancel_mark();
                self.changed(Ok(()), window, cx);
                window.prevent_default();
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
        if m.secondary(cx) && !m.alt && !m.shift {
            match key.key.as_str() {
                "a" => self.buffer.select_all(),
                "c" | "x" => {
                    let selection = self.buffer.selection();
                    if !selection.is_empty() {
                        cx.write_to_clipboard(ClipboardItem::new_string(
                            self.buffer.display()[selection].to_owned(),
                        ));
                        if key.key == "x" {
                            self.buffer.delete(false);
                            self.changed(Ok(()), window, cx);
                        }
                    }
                }
                "v" => {
                    if let Some(text) = cx.read_from_clipboard().and_then(|item| item.text()) {
                        let result = self.buffer.replace(None, &text);
                        self.changed(result, window, cx);
                    }
                }
                _ => return,
            }
        } else if !(m.control || m.alt || m.platform || m.function) {
            match key.key.as_str() {
                "left" => self.buffer.move_horizontal(false, m.shift),
                "right" => self.buffer.move_horizontal(true, m.shift),
                "home" => self.buffer.move_edge(false, m.shift),
                "end" => self.buffer.move_edge(true, m.shift),
                "backspace" | "delete" => {
                    self.buffer.delete(key.key == "delete");
                    self.changed(Ok(()), window, cx);
                }
                _ => return, // native text events and host commands remain independent
            }
        } else {
            return;
        }
        self.selection_changed(window, cx);
        window.prevent_default();
        cx.stop_propagation();
    }

    fn index_at(&self, at: Point<Pixels>) -> Option<usize> {
        let geometry = self.geometry.as_ref()?;
        if geometry.text != self.buffer.display() {
            return None;
        }
        if geometry.text.is_empty() {
            return Some(0);
        }
        Some(
            geometry
                .line
                .closest_index_for_x(at.x - geometry.bounds.left() + geometry.scroll),
        )
    }

    fn clicked(&mut self, event: &MouseDownEvent, window: &mut Window, cx: &mut Context<Self>) {
        self.focus.focus(window, cx);
        if self.buffer.marked().is_some() {
            self.buffer.cancel_mark();
            self.dragging = false;
            self.changed(Ok(()), window, cx);
            return; // previous shaped geometry no longer describes the text
        }
        if let Some(at) = self.index_at(event.position) {
            if event.modifiers.shift {
                self.buffer.select(self.buffer.anchor(), at);
            } else {
                self.buffer.select(at, at);
            }
            self.dragging = true;
        }
        self.selection_changed(window, cx);
    }

    fn dragged(&mut self, event: &MouseMoveEvent, window: &mut Window, cx: &mut Context<Self>) {
        if self.dragging
            && event.dragging()
            && let Some(at) = self.index_at(event.position)
        {
            self.buffer.select(self.buffer.anchor(), at);
            self.selection_changed(window, cx);
        }
    }
}

impl Focusable for TextField {
    fn focus_handle(&self, _: &App) -> FocusHandle {
        self.focus.clone()
    }
}
