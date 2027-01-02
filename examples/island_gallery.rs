//! A bottom activity island that expands, recedes and remembers its draft.
//! Run with `cargo run --locked --example island_gallery`.
use bd_gui::{
    Icon, Island, IslandAlignment, IslandAnchor, IslandState, Role, TextField, canvas_bg, color,
    icon_button,
    prelude::*,
    ui::{Context, Entity, IntoElement, Render, Window, div, px},
};

struct Gallery {
    island: Island,
    state: IslandState,
    draft: Entity<TextField>,
    anchored: bool,
    reversed: bool,
}

impl Gallery {
    fn new(cx: &mut Context<Self>, anchored: bool) -> Self {
        let draft = cx.new(|cx| {
            TextField::try_new("Draft", "Add a thought…", "", 4096, cx).expect("fixture text")
        });
        cx.observe(&draft, |_, _, cx| cx.notify()).detach();
        Self {
            island: Island::new(IslandAnchor::Bottom, (256., 48.), (480., 208.)).with_alignment(
                if anchored {
                    IslandAlignment::Trailing
                } else {
                    IslandAlignment::Center
                },
            ),
            state: IslandState::Compact,
            draft,
            anchored,
            reversed: false,
        }
    }
}

impl Render for Gallery {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let expanded = self.state == IslandState::Expanded;
        let compact = bd_gui::row()
            .size_full()
            .items_center()
            .px_3()
            .gap_2()
            .child(bd_gui::icon_view(Icon::Sparkle, 20., Role::Accent))
            .child(div().flex_1().truncate().child("Draft"))
            .child(
                icon_button(
                    "expand-island",
                    if expanded {
                        Icon::Restore
                    } else {
                        Icon::Expand
                    },
                    if expanded {
                        "Collapse draft"
                    } else {
                        "Expand draft"
                    },
                    expanded,
                )
                .on_click(cx.listener(|this, _, _, cx| {
                    this.state = if this.state == IslandState::Expanded {
                        IslandState::Compact
                    } else {
                        IslandState::Expanded
                    };
                    cx.notify();
                })),
            )
            .child(
                icon_button("dismiss-island", Icon::Close, "Dismiss draft", false).on_click(
                    cx.listener(|this, _, _, cx| {
                        this.state = IslandState::Dismissed;
                        cx.notify();
                    }),
                ),
            );
        let details = div()
            .size_full()
            .flex()
            .flex_col()
            .gap_3()
            .p_5()
            .child(div().text_lg().child("Working thought"))
            .child(self.draft.clone())
            .child(
                div()
                    .text_sm()
                    .text_color(color(Role::Muted))
                    .child(format!(
                        "{} characters",
                        self.draft.read(cx).text().chars().count()
                    )),
            );
        let overlay = self.island.render(
            window,
            self.state,
            bd_gui::motion::MotionPolicy::standard(),
            compact,
            details,
        );
        let client = bd_gui::is_client_decorated(window);
        let header = bd_gui::titlebar_shell()
            .when(self.anchored, |header| {
                header.child(
                    icon_button(
                        "reverse-sections",
                        Icon::ViewList,
                        "Reverse sections",
                        self.reversed,
                    )
                    .on_click(cx.listener(|this, _, _, cx| {
                        this.reversed = !this.reversed;
                        cx.notify();
                    })),
                )
            })
            .when(self.state == IslandState::Dismissed, |header| {
                header.child(
                    icon_button("show-island", Icon::Sparkle, "Show draft island", false).on_click(
                        cx.listener(|this, _, _, cx| {
                            this.state = IslandState::Compact;
                            cx.notify();
                        }),
                    ),
                )
            })
            .child(bd_gui::drag_spacer(client))
            .child(bd_gui::header_window_buttons(window, |_, w, _| {
                w.remove_window()
            }));
        let mut sections = [
            "Surface composition",
            "Shared motion",
            "Appearance",
            "Interface components",
        ];
        if self.reversed {
            sections.reverse();
        }
        let work = div()
            .size_full()
            .flex()
            .flex_col()
            .gap_5()
            .p_8()
            .bg(canvas_bg())
            .child(div().text_2xl().child("Project notes"))
            .children(sections.into_iter().map(|section| {
                div()
                    .py_3()
                    .border_b_1()
                    .border_color(color(Role::Border).opacity(0.36))
                    .child(section)
            }));
        bd_gui::window_frame(window)
            .flex()
            .flex_col()
            .child(header)
            .child(
                div()
                    .relative()
                    .flex_1()
                    .min_h(px(0.))
                    .overflow_hidden()
                    .child(work)
                    .children(overlay),
            )
            .children(bd_gui::resize_grips(window))
    }
}

fn main() {
    let anchored = std::env::args().any(|arg| arg == "--anchored");
    let spec = bd_gui::AppWindowSpec::standard("org.babydragon.island-gallery")
        .expect("valid gallery ID")
        .with_title("Activity island")
        .with_transparent(true);
    bd_gui::RuntimeApp::new().run_window(spec, move |_, cx| Gallery::new(cx, anchored));
}
