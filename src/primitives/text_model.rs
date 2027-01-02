//! Bounded single-line editor state, independent of GPUI, with grapheme motion
//! and explicit UTF-16/UTF-8 conversion at native input boundaries.

use std::ops::Range;
use unicode_segmentation::UnicodeSegmentation;

/// Reject invalid field data without changing the buffer.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TextError {
    /// A single-line field was given a control or line separator.
    Multiline,
    /// The requested content exceeds the declared byte limit.
    TooLong,
    /// A native surrounding replacement conflicts with an active preedit.
    CompositionConflict,
}

impl std::fmt::Display for TextError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(match self {
            Self::Multiline => "text must be a single line",
            Self::TooLong => "text exceeds the field's limit",
            Self::CompositionConflict => "text conflicts with an active composition",
        })
    }
}
impl std::error::Error for TextError {}

/// A bounded text field. The host owns persistence and any submitted action.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TextBuffer {
    text: String,
    anchor: usize,
    caret: usize,
    limit: usize,
    preedit: Option<Preedit>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
struct Preedit {
    original: String,
    original_anchor: usize,
    original_caret: usize,
    marked: Range<usize>,
}

fn allowed(text: &str) -> bool {
    !text
        .chars()
        .any(|c| c.is_control() || matches!(c, '\u{2028}' | '\u{2029}'))
}

impl TextBuffer {
    /// Create a single-line field with an explicit maximum UTF-8 byte count.
    pub fn try_new(text: impl Into<String>, limit: usize) -> Result<Self, TextError> {
        let text = text.into();
        if !allowed(&text) {
            return Err(TextError::Multiline);
        }
        if text.len() > limit {
            return Err(TextError::TooLong);
        }
        let caret = text.len();
        Ok(Self {
            text,
            anchor: caret,
            caret,
            limit,
            preedit: None,
        })
    }

    /// Replace the whole field programmatically, with the same validation as user input.
    pub fn set_text(&mut self, text: impl Into<String>) -> Result<(), TextError> {
        *self = Self::try_new(text, self.limit)?;
        Ok(())
    }

    /// Committed text; temporary IME preedit is excluded.
    pub fn committed(&self) -> &str {
        self.preedit
            .as_ref()
            .map_or(&self.text, |mark| &mark.original)
    }

    /// Current visible text including composition.
    pub fn display(&self) -> &str {
        &self.text
    }

    /// Ordered byte selection.
    pub fn selection(&self) -> Range<usize> {
        self.anchor.min(self.caret)..self.anchor.max(self.caret)
    }

    /// Fixed selection end in bytes.
    pub const fn anchor(&self) -> usize {
        self.anchor
    }

    /// Active selection end in bytes.
    pub const fn caret(&self) -> usize {
        self.caret
    }

    /// Whether the active end precedes the anchor.
    pub const fn reversed(&self) -> bool {
        self.caret < self.anchor
    }

    /// Current marked bytes, if an IME composition is in progress.
    pub fn marked(&self) -> Option<Range<usize>> {
        self.preedit.as_ref().map(|mark| mark.marked.clone())
    }

    /// Set the selection with grapheme-safe byte offsets.
    pub fn select(&mut self, anchor: usize, caret: usize) {
        self.anchor = self.snap(anchor, false);
        self.caret = self.snap(caret, false);
    }

    /// Move by one grapheme cluster or collapse an existing selection.
    pub fn move_horizontal(&mut self, forward: bool, extend: bool) {
        let sel = self.selection();
        let next = if !extend && !sel.is_empty() {
            if forward { sel.end } else { sel.start }
        } else if forward {
            self.text
                .grapheme_indices(true)
                .map(|(i, _)| i)
                .find(|&i| i > self.caret)
                .unwrap_or(self.text.len())
        } else {
            self.text
                .grapheme_indices(true)
                .map(|(i, _)| i)
                .take_while(|&i| i < self.caret)
                .last()
                .unwrap_or(0)
        };
        self.caret = next;
        if !extend {
            self.anchor = next;
        }
    }

    /// Move to the beginning or end of the line.
    pub fn move_edge(&mut self, end: bool, extend: bool) {
        self.caret = if end { self.text.len() } else { 0 };
        if !extend {
            self.anchor = self.caret;
        }
    }

    /// Select all committed/visible text.
    pub fn select_all(&mut self) {
        self.anchor = 0;
        self.caret = self.text.len();
    }

    /// Remove the selected text, or one grapheme before/after the caret.
    pub fn delete(&mut self, forward: bool) {
        if self.selection().is_empty() {
            self.move_horizontal(forward, true);
        }
        let _ = self.replace(None, "");
    }

    /// Convert a native UTF-16 range, expanding nonempty endpoints to scalar boundaries.
    pub fn from_utf16(&self, range: Range<usize>) -> Range<usize> {
        let end = utf16_byte(&self.text, range.end.max(range.start), true);
        let start = if range.is_empty() {
            end
        } else {
            utf16_byte(&self.text, range.start, false)
        };
        start..end
    }

    /// Convert a byte range (clamped to scalar boundaries) to UTF-16 units.
    pub fn to_utf16(&self, range: Range<usize>) -> Range<usize> {
        let units = |at| {
            self.text[..floor_char(&self.text, at)]
                .encode_utf16()
                .count()
        };
        units(range.start)..units(range.end.max(range.start))
    }

    /// Replace an explicit native range, the marked text, or the current selection.
    /// A commit replaces the current preedit rather than duplicating it.
    pub fn replace(&mut self, native: Option<Range<usize>>, text: &str) -> Result<(), TextError> {
        let range = self.target(native)?;
        self.validate(&range, text)?;
        self.text.replace_range(range.clone(), text);
        let end = self.snap(range.start + text.len(), true);
        self.anchor = end;
        self.caret = end;
        self.preedit = None;
        Ok(())
    }

    /// Display IME text without committing it. Native selection offsets are
    /// relative to the new marked text. A later cancel restores the exact original.
    pub fn mark(
        &mut self,
        native: Option<Range<usize>>,
        text: &str,
        selection: Option<Range<usize>>,
    ) -> Result<(), TextError> {
        // An empty preedit is cancellation, not an implicit deletion of the
        // original selection. This matches the multiline document session.
        if text.is_empty() {
            self.cancel_mark();
            return Ok(());
        }
        let range = self.target(native)?;
        self.validate(&range, text)?;
        let before = self.preedit.take().unwrap_or_else(|| Preedit {
            original: self.text.clone(),
            original_anchor: self.anchor,
            original_caret: self.caret,
            marked: range.clone(),
        });
        self.text.replace_range(range.clone(), text);
        let mark = range.start..range.start + text.len();
        let relative = selection.unwrap_or_else(|| {
            let n = text.encode_utf16().count();
            n..n
        });
        let end = utf16_byte(text, relative.end.max(relative.start), true);
        let start = if relative.is_empty() {
            end
        } else {
            utf16_byte(text, relative.start, false)
        };
        self.anchor = mark.start + start;
        self.caret = mark.start + end;
        self.preedit = Some(Preedit {
            marked: mark,
            ..before
        });
        Ok(())
    }

    /// Commit the visible composition without changing its bytes.
    pub fn commit_mark(&mut self) {
        self.preedit = None;
        self.select(self.anchor, self.caret);
    }

    /// Discard temporary composition and restore the prior selection.
    pub fn cancel_mark(&mut self) {
        if let Some(mark) = self.preedit.take() {
            self.text = mark.original;
            self.anchor = mark.original_anchor;
            self.caret = mark.original_caret;
        }
    }

    fn target(&self, native: Option<Range<usize>>) -> Result<Range<usize>, TextError> {
        let requested = native.map(|range| self.from_utf16(range));
        if let Some(marked) = self.marked() {
            // An unrelated explicit range could commit unrelated preedit
            // bytes accidentally. Fail closed like bd-editor's native session.
            if requested.as_ref().is_some_and(|range| *range != marked) {
                return Err(TextError::CompositionConflict);
            }
            return Ok(marked);
        }
        Ok(requested.unwrap_or_else(|| self.selection()))
    }

    fn validate(&self, range: &Range<usize>, text: &str) -> Result<(), TextError> {
        if !allowed(text) {
            return Err(TextError::Multiline);
        }
        if self
            .text
            .len()
            .saturating_sub(range.len())
            .saturating_add(text.len())
            > self.limit
        {
            return Err(TextError::TooLong);
        }
        Ok(())
    }

    fn snap(&self, at: usize, forward: bool) -> usize {
        let at = at.min(self.text.len());
        let mut offsets = self
            .text
            .grapheme_indices(true)
            .map(|(i, _)| i)
            .chain(std::iter::once(self.text.len()));
        if forward {
            offsets.find(|&i| i >= at).unwrap_or(self.text.len())
        } else {
            offsets.take_while(|&i| i <= at).last().unwrap_or(0)
        }
    }
}

fn floor_char(text: &str, at: usize) -> usize {
    let mut at = at.min(text.len());
    while !text.is_char_boundary(at) {
        at -= 1;
    }
    at
}

fn utf16_byte(text: &str, units: usize, forward: bool) -> usize {
    let mut count = 0;
    for (byte, ch) in text.char_indices() {
        if units <= count {
            return byte;
        }
        count += ch.len_utf16();
        if units < count {
            return if forward { byte + ch.len_utf8() } else { byte };
        }
    }
    text.len()
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn graphemes_and_utf16_boundaries_are_safe() {
        let mut field = TextBuffer::try_new("a👩‍💻e\u{301}", 64).unwrap();
        field.delete(false);
        assert_eq!(field.committed(), "a👩‍💻");
        field.delete(false);
        assert_eq!(field.committed(), "a");
        let field = TextBuffer::try_new("a😀b", 64).unwrap();
        assert_eq!(field.from_utf16(2..2), 5..5);
        assert_eq!(field.from_utf16(1..2), 1..5);
    }

    #[test]
    fn composition_stays_temporary_and_cancel_restores_selection() {
        let mut field = TextBuffer::try_new("abc", 32).unwrap();
        field.select(1, 2);
        field.mark(None, "か", None).unwrap();
        assert_eq!(field.display(), "aかc");
        assert_eq!(field.committed(), "abc");
        field.mark(None, "かな", None).unwrap();
        field.cancel_mark();
        assert_eq!(field.display(), "abc");
        assert_eq!(field.selection(), 1..2);
        field.mark(None, "か", None).unwrap();
        field.replace(None, "かな").unwrap();
        assert_eq!(field.committed(), "aかなc");
        assert!(field.marked().is_none());
    }

    #[test]
    fn preedit_replacement_is_explicit_and_empty_mark_cancels() {
        let mut field = TextBuffer::try_new("abc", 32).unwrap();
        field.select(1, 2);
        field.mark(None, "😀", Some(1..1)).unwrap();
        assert_eq!(field.marked(), Some(1..5));
        assert_eq!(field.selection(), 5..5);
        assert_eq!(
            field.replace(Some(0..1), "X"),
            Err(TextError::CompositionConflict)
        );
        assert_eq!(field.committed(), "abc");
        field.mark(None, "", None).unwrap();
        assert_eq!(field.selection(), 1..2);
        assert_eq!(field.display(), "abc");
        field.mark(None, "かな", None).unwrap();
        field.replace(None, "仮名").unwrap();
        assert_eq!(field.committed(), "a仮名c");
    }

    #[test]
    fn rejects_overflow_and_multiline_without_mutation() {
        let mut field = TextBuffer::try_new("a", 4).unwrap();
        let original = field.clone();
        assert_eq!(field.replace(None, "\n"), Err(TextError::Multiline));
        assert_eq!(field.replace(None, "😀"), Err(TextError::TooLong));
        assert_eq!(field, original);
    }
}
