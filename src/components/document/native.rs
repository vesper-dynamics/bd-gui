//! Native UTF-16 editing and geometry requests for the multiline field.
use super::DocumentField;
use bd_editor::document::Selection;
use gpui::{Bounds, Context, EntityInputHandler, Pixels, Point, UTF16Selection, Window};
use std::ops::Range;
impl EntityInputHandler for DocumentField {
    fn text_for_range(
        &mut self,
        range: Range<usize>,
        actual: &mut Option<Range<usize>>,
        _: &mut Window,
        _: &mut Context<Self>,
    ) -> Option<String> {
        let bytes = self.session.from_native(range);
        *actual = Some(self.session.to_native(bytes.clone()));
        self.session.display().read(bytes)
    }
    fn selected_text_range(
        &mut self,
        _: bool,
        _: &mut Window,
        _: &mut Context<Self>,
    ) -> Option<UTF16Selection> {
        let sel = self.session.selection();
        Some(UTF16Selection {
            range: self.session.to_native(sel.range()),
            reversed: sel.head < sel.anchor,
        })
    }
    fn set_selected_text_range(
        &mut self,
        range: Range<usize>,
        w: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let bytes = self.session.from_native(range);
        self.session.select(Selection {
            anchor: bytes.start,
            head: bytes.end,
        });
        self.moved(w, cx);
    }
    fn text_length_utf16(&mut self, _: &mut Window, _: &mut Context<Self>) -> Option<usize> {
        let s = self.session.display();
        Some(self.session.to_native(0..s.bytes()).end)
    }
    fn marked_text_range(&self, _: &mut Window, _: &mut Context<Self>) -> Option<Range<usize>> {
        self.session.marked().map(|r| self.session.to_native(r))
    }
    fn unmark_text(&mut self, w: &mut Window, cx: &mut Context<Self>) {
        if !self.bindings.typing() {
            return;
        }
        let r = self.session.commit_mark();
        self.changed(r, w, cx);
    }
    fn replace_text_in_range(
        &mut self,
        range: Option<Range<usize>>,
        text: &str,
        w: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if !self.bindings.typing() {
            return;
        }
        let r = self.session.replace(range, text);
        self.changed(r, w, cx);
    }
    fn replace_and_mark_text_in_range(
        &mut self,
        range: Option<Range<usize>>,
        text: &str,
        selected: Option<Range<usize>>,
        w: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if !self.bindings.typing() {
            return;
        }
        let r = self.session.mark(range, text, selected);
        self.changed(r, w, cx);
    }
    fn bounds_for_range(
        &mut self,
        range: Range<usize>,
        _: Bounds<Pixels>,
        _: &mut Window,
        _: &mut Context<Self>,
    ) -> Option<Bounds<Pixels>> {
        let range = self.session.from_native(range);
        self.geometry.as_ref()?.bounds(range).into_iter().next()
    }
    fn selection_bounds_for_range(
        &mut self,
        range: Range<usize>,
        _: Bounds<Pixels>,
        _: &mut Window,
        _: &mut Context<Self>,
    ) -> Vec<Bounds<Pixels>> {
        self.geometry
            .as_ref()
            .map_or_else(Vec::new, |g| g.bounds(self.session.from_native(range)))
    }
    fn character_index_for_point(
        &mut self,
        at: Point<Pixels>,
        _: &mut Window,
        _: &mut Context<Self>,
    ) -> Option<usize> {
        let i = self.geometry.as_ref()?.hit(at)?;
        Some(self.session.to_native(i..i).start)
    }
}
