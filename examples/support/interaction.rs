//! Synthetic reference page for shared command, virtual row and settings models.
use bd_gui::{
    ActionAvailability, Axis, ButtonVariant, Role, Tree, action_button, card, col, color,
    command::{Chord, Command, Modifiers, Registry},
    command_menu, list_row,
    model::{Draft, Stream},
    row, section_label, shortcut, virtual_list,
};
use gpui::{Context, IntoElement, Render, UniformListScrollHandle, Window, div, prelude::*, px};

/// Fixed-height list row with a visible and accessible label.
fn record_row(
    id: impl Into<gpui::ElementId>,
    selected: bool,
    label: impl Into<gpui::SharedString>,
) -> gpui::Stateful<gpui::Div> {
    let label = label.into();
    list_row(id, selected)
        .aria_label(label.clone())
        .h(bd_gui::scale_font(px(28.)))
        .flex()
        .items_center()
        .child(label)
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Action {
    Toggle,
    Apply,
    Cancel,
    Busy,
}

pub struct Demo {
    registry: Registry<Action>,
    settings: Draft<bool>,
    current: bool,
    log: Stream<String>,
    scroll: UniformListScrollHandle,
    scrollbar: bd_gui::ScrollbarState,
    selected: Option<usize>,
    tree: Tree<u8>,
    revision: u64,
    dropped: Option<usize>,
}
impl Demo {
    pub fn new() -> Self {
        let command = |action, label, description, key: &str, availability| Command {
            action,
            label,
            description,
            availability,
            shortcut: Chord::new(
                key,
                Modifiers {
                    ctrl: true,
                    ..Default::default()
                },
            ),
        };
        Self {
            registry: Registry::new(vec![
                command(
                    Action::Toggle,
                    "Toggle preference",
                    "Ctrl+T",
                    "t",
                    ActionAvailability::Ready,
                ),
                command(
                    Action::Apply,
                    "Apply draft",
                    "Ctrl+S",
                    "s",
                    ActionAvailability::Ready,
                ),
                command(
                    Action::Cancel,
                    "Cancel draft",
                    "Ctrl+R",
                    "r",
                    ActionAvailability::Ready,
                ),
                command(
                    Action::Busy,
                    "Unavailable operation",
                    "Disabled",
                    "b",
                    ActionAvailability::Busy,
                ),
            ])
            .expect("known unique commands"),
            settings: Draft::new(false),
            current: false,
            log: Stream::new(6),
            scroll: UniformListScrollHandle::new(),
            scrollbar: Default::default(),
            selected: None,
            tree: Tree::default(),
            revision: 0,
            dropped: None,
        }
    }
    fn apply(&mut self, action: Action, cx: &mut Context<Self>) {
        if self.registry.activate(action).is_none() {
            return;
        }
        match action {
            Action::Toggle => self.settings.edit(!*self.settings.value()),
            Action::Apply => {
                if let Some(next) = self.settings.proposed(&self.current).copied() {
                    self.current = next;
                    self.settings = Draft::new(next);
                }
            }
            Action::Cancel => self.settings.cancel(),
            Action::Busy => return,
        }
        self.log.push(format!(
            "Setting: {} · draft: {}",
            self.current,
            self.settings.value()
        ));
        cx.notify();
    }
}
impl Render for Demo {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let entity = cx.entity().clone();
        let handle = entity.clone();
        let select = entity.clone();
        let menu = command_menu(&self.registry, move |action, _, app| {
            handle.update(app, |this, cx| this.apply(action, cx));
        });
        let list = virtual_list(
            "million-rows",
            1_000_000,
            &self.scroll,
            move |index, _, app| {
                let selected = select.read(app).selected == Some(index);
                let click = select.clone();
                record_row(
                    ("sample-row", index),
                    selected,
                    format!("Record {:07}", index + 1),
                )
                .child(
                    div()
                        .ml_auto()
                        .text_color(color(Role::Muted))
                        .child("Synthetic"),
                )
                .on_click(move |_, _, app| {
                    click.update(app, |this, cx| {
                        this.selected = Some(index);
                        cx.notify();
                    })
                })
            },
        );
        let nodes = [
            (0, &0, "Workspace"),
            (1, &1, "Documents"),
            (1, &2, "Music"),
            (0, &3, "Archive"),
        ];
        let tree =
            self.tree
                .visible(nodes.into_iter())
                .fold(col(), |col, (depth, collapsed, label)| {
                    col.child(
                        div()
                            .pl(px(depth as f32 * 18.))
                            .child(format!("{} {label}", if collapsed { "▸" } else { "▾" })),
                    )
                });
        let source = bd_gui::drag::source(
            record_row("drag-sample", false, "Drag synthetic record"),
            bd_gui::model::Drag {
                source: 1usize,
                revision: self.revision,
            },
            "Synthetic record",
        );
        let target = bd_gui::drag::target(
            record_row(
                "drop-sample",
                self.dropped.is_some(),
                if self.dropped.is_some() {
                    "Record received"
                } else {
                    "Drop here"
                },
            ),
            cx.listener(|this, drag: &bd_gui::model::Drag<usize>, _, cx| {
                if let Some(intent) = drag.drop_on(2, this.revision) {
                    this.dropped = Some(intent.source);
                    this.revision = this.revision.saturating_add(1);
                    cx.notify();
                }
            }),
        );
        div()
            .flex()
            .flex_col()
            .gap_3()
            .p_4()
            .size_full()
            .on_key_down(cx.listener(|this, event, w, cx| {
                if !w.default_prevented()
                    && let Some(action) =
                        shortcut(event).and_then(|key| this.registry.shortcut(&key))
                {
                    this.apply(action, cx);
                    w.prevent_default();
                    cx.stop_propagation();
                }
            }))
            .child(
                row()
                    .gap_3()
                    .child(
                        card()
                            .flex_1()
                            .p_3()
                            .child(section_label("Action registry / settings draft"))
                            .child(menu)
                            .child(format!(
                                "Saved in memory: {} · draft: {}",
                                self.current,
                                self.settings.value()
                            )),
                    )
                    .child(
                        card()
                            .flex_1()
                            .p_3()
                            .child(section_label("Tree and bounded stream"))
                            .child(action_button(
                                "toggle-tree",
                                "Toggle workspace",
                                ButtonVariant::Secondary,
                                ActionAvailability::Ready,
                                cx.listener(|this, _, _, cx| {
                                    this.tree.toggle(0);
                                    cx.notify();
                                }),
                            ))
                            .child(tree)
                            .child(format!("Evicted stream rows: {}", self.log.dropped()))
                            .children(
                                self.log
                                    .rows()
                                    .iter()
                                    .map(|s| div().text_color(color(Role::Muted)).child(s.clone())),
                            ),
                    ),
            )
            .child(row().child(source).child(target).child(action_button(
                "keyboard-drop",
                "Move sample",
                ButtonVariant::Secondary,
                ActionAvailability::Ready,
                cx.listener(|this, _, _, cx| {
                    let drag = bd_gui::model::Drag {
                        source: 1usize,
                        revision: this.revision,
                    };
                    if let Some(intent) = drag.drop_on(2, this.revision) {
                        this.dropped = Some(intent.source);
                        this.revision = this.revision.saturating_add(1);
                        cx.notify();
                    }
                }),
            )))
            .child(
                card()
                    .flex_1()
                    .min_h(px(100.))
                    .p_2()
                    .flex()
                    .flex_col()
                    .child(section_label("Virtual table · 1,000,000 rows"))
                    .child(
                        row()
                            .flex_1()
                            .min_h(px(0.))
                            .child(div().flex_1().h_full().child(list))
                            .child(bd_gui::scrollbar(
                                "million-scrollbar",
                                &self.scroll,
                                Axis::Vertical,
                                self.scrollbar.clone(),
                                cx,
                            )),
                    ),
            )
    }
}
