//! AccessKit text-run adapter for the shared native editable controls. Byte
//! offsets are validated against the exact text presented in the last tree.
use accesskit::{Node, NodeId, Rect, Role, TextDirection, TextPosition, TextSelection};
use gpui::A11ySubtreeBuilder;
use std::{cell::RefCell, ops::Range, rc::Rc};
use unicode_segmentation::UnicodeSegmentation;

#[cfg(feature = "document")]
pub(crate) const EXCERPT_BYTES: usize = 64 * 1024;
#[cfg(feature = "document")]
pub(crate) const EXCERPT_LINES: usize = 1024;

#[derive(Clone)]
pub(crate) struct RunSpec {
    pub start: usize,
    pub text: String,
    pub bounds: Option<Rect>,
    /// Shaped physical X positions for character boundaries, including end.
    /// Mixed-direction runs omit these optional positions rather than lie.
    pub advances: Option<Vec<f32>>,
}
impl RunSpec {
    pub fn new(start: usize, text: String) -> Self {
        Self {
            start,
            text,
            bounds: None,
            advances: None,
        }
    }
}
struct Run {
    id: NodeId,
    spec: RunSpec,
    boundaries: Vec<usize>,
}
#[derive(Default)]
pub(crate) struct TextMap {
    runs: Vec<Run>,
}
pub(crate) type SharedMap = Rc<RefCell<TextMap>>;
pub(crate) fn map() -> SharedMap {
    Rc::new(RefCell::new(TextMap::default()))
}

pub(crate) fn boundaries(text: &str) -> Vec<usize> {
    let mut b = vec![0];
    for (start, g) in text.grapheme_indices(true) {
        // AccessKit encodes each selectable character length in a u8. A
        // pathological >255-byte combining cluster must split into scalars
        // instead of overflowing; the editor still snaps requested motion.
        if g.len() > u8::MAX as usize {
            b.extend(g.char_indices().skip(1).map(|(at, _)| start + at));
        }
        b.push(start + g.len());
    }
    b
}
fn node(spec: &RunSpec, boundaries: &[usize]) -> Node {
    let mut n = Node::new(Role::TextRun);
    n.set_value(spec.text.clone());
    let lengths: Vec<u8> = boundaries.windows(2).map(|w| (w[1] - w[0]) as u8).collect();
    n.set_character_lengths(lengths);
    let words: Vec<u8> = spec
        .text
        .unicode_word_indices()
        .filter_map(|(at, _)| {
            boundaries
                .binary_search(&at)
                .ok()
                .and_then(|i| u8::try_from(i).ok())
        })
        .collect();
    // Word indices in AccessKit are also u8; omit optional word geometry for
    // long lines rather than truncate the set or return incorrect boundaries.
    if boundaries.len() <= 256 {
        n.set_word_starts(words);
    }
    if let Some(rect) = spec.bounds {
        n.set_bounds(rect);
    }
    if let Some(xs) = &spec.advances
        && xs.len() == boundaries.len()
        && xs.iter().all(|x| x.is_finite())
    {
        let inc = xs.windows(2).all(|w| w[0] <= w[1]);
        let dec = xs.windows(2).all(|w| w[0] >= w[1]);
        if inc || dec {
            let origin = if inc {
                xs[0]
            } else {
                xs.last().copied().unwrap_or(0.)
            };
            n.set_text_direction(if inc {
                TextDirection::LeftToRight
            } else {
                TextDirection::RightToLeft
            });
            n.set_character_positions(
                xs[..xs.len() - 1]
                    .iter()
                    .map(|x| if inc { *x - origin } else { origin - *x })
                    .collect::<Vec<_>>(),
            );
            n.set_character_widths(
                xs.windows(2)
                    .map(|w| (w[1] - w[0]).abs())
                    .collect::<Vec<_>>(),
            );
        }
    }
    n
}
impl TextMap {
    pub fn resolve(
        &self,
        selection: &TextSelection,
        mut current: impl FnMut(Range<usize>) -> Option<String>,
    ) -> Option<(usize, usize)> {
        let mut offset = |position: &TextPosition| {
            let run = self.runs.iter().find(|r| r.id == position.node)?;
            let end = run.spec.start + run.spec.text.len();
            if current(run.spec.start..end).as_deref() != Some(&run.spec.text) {
                return None;
            }
            run.boundaries
                .get(position.character_index)
                .map(|n| run.spec.start + n)
        };
        Some((offset(&selection.anchor)?, offset(&selection.focus)?))
    }
    fn position(&self, at: usize) -> Option<TextPosition> {
        let run = self
            .runs
            .iter()
            .find(|r| at >= r.spec.start && at < r.spec.start + r.spec.text.len())
            .or_else(|| {
                self.runs
                    .last()
                    .filter(|r| at == r.spec.start + r.spec.text.len())
            })?;
        let relative = at - run.spec.start;
        // IME selection might be scalar-aligned inside a displayed cluster.
        // Report the nearest preceding accessible character boundary.
        let index = run
            .boundaries
            .partition_point(|&n| n <= relative)
            .saturating_sub(1);
        Some(TextPosition {
            node: run.id,
            character_index: index,
        })
    }
}
/// Record stable child ids and native text-position offsets in the latest
/// successful accessibility tree. Parent selection refers only to present nodes.
pub(crate) fn publish(
    builder: &mut A11ySubtreeBuilder<'_>,
    target: &SharedMap,
    specs: Vec<RunSpec>,
    anchor: usize,
    head: usize,
) {
    let mut latest = TextMap::default();
    for spec in specs {
        let id = builder.synthetic_node_id(("text-run", spec.start));
        let boundaries = boundaries(&spec.text);
        if builder.push_child(id, node(&spec, &boundaries)) {
            latest.runs.push(Run {
                id,
                spec,
                boundaries,
            });
        }
    }
    if let (Some(anchor), Some(focus)) = (latest.position(anchor), latest.position(head)) {
        builder
            .parent_node()
            .set_text_selection(TextSelection { anchor, focus });
    }
    *target.borrow_mut() = latest;
}
#[cfg(feature = "document")]
pub(crate) fn lines(start: usize, text: String) -> Vec<RunSpec> {
    let mut at = start;
    let mut runs = text
        .split_inclusive('\n')
        .map(|line| {
            let spec = RunSpec::new(at, line.to_owned());
            at += line.len();
            spec
        })
        .collect::<Vec<_>>();
    if runs.is_empty() || text.ends_with('\n') {
        runs.push(RunSpec::new(at, String::new()));
    }
    runs
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn grapheme_lengths_are_bounded_and_accurate() {
        let text = "e\u{301}😀\n";
        let b = boundaries(text);
        let n = node(&RunSpec::new(0, text.into()), &b);
        assert_eq!(n.character_lengths(), &[3, 4, 1]);
        let long = format!("a{}", "\u{301}".repeat(160));
        let b = boundaries(&long);
        assert_eq!(*b.last().unwrap(), long.len());
        assert!(b.windows(2).all(|w| w[1] - w[0] <= 255));
    }
    #[test]
    fn selection_rejects_stale_run_and_out_of_range_index() {
        let spec = RunSpec::new(7, "a😀".into());
        let map = TextMap {
            runs: vec![Run {
                id: NodeId(10),
                boundaries: boundaries(&spec.text),
                spec,
            }],
        };
        let sel = TextSelection {
            anchor: TextPosition {
                node: NodeId(10),
                character_index: 2,
            },
            focus: TextPosition {
                node: NodeId(10),
                character_index: 0,
            },
        };
        assert_eq!(
            map.resolve(&sel, |r| {
                assert_eq!(r, 7..12);
                Some("a😀".into())
            }),
            Some((12, 7))
        );
        assert!(map.resolve(&sel, |_| Some("changed".into())).is_none());
        let invalid = TextSelection {
            focus: TextPosition {
                node: NodeId(10),
                character_index: 9,
            },
            ..sel
        };
        assert!(map.resolve(&invalid, |_| Some("a😀".into())).is_none());
    }
}
