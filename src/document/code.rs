//! Optional source presentation: the host supplies lexical roles and verified line markers.
use crate::Role;
use std::{collections::BTreeMap, ops::Range};

/// Lexical roles are byte ranges in a single original line; invalid ranges are ignored.
pub type SyntaxLine = fn(&str) -> Vec<(Range<usize>, Role)>;

/// Source-specific appearance without owning any document or changing editing semantics.
pub struct CodePresentation {
    /// Show one-based line numbers and reserve a small gutter.
    pub line_numbers: bool,
    /// Optional syntax role classifier.
    pub syntax: Option<SyntaxLine>,
    /// One-based line marker roles for the current snapshot.
    pub markers: BTreeMap<usize, Role>,
}
impl Default for CodePresentation {
    fn default() -> Self {
        Self {
            line_numbers: true,
            syntax: None,
            markers: BTreeMap::new(),
        }
    }
}
