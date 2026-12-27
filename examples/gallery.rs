//! Standalone `bd-gui` component & theme gallery (second consumer of `bd-gui`).
//!
//! Run with: `cargo run --locked --example gallery`
use bd_gui::{
    ActionAvailability, AppWindowSpec, ButtonVariant, DesktopTheme, Icon, Role, TextField,
    action_button, active_theme, badge, banner, button_variant, canvas_bg, card, col, color,
    drag_spacer, icon_button, kbd, keyboard_group, modal_backdrop, modal_card, pill, progress_bar,
    resize_grips, row, section_label, segmented_track, set_theme, status_badge, titlebar_shell,
    toggle_row,
};
use gpui::{App, Context, Entity, Window, div, prelude::*, px};

struct Gallery {
    tab: usize,
    reduced_motion: bool,
    show_modal: bool,
    progress: f32,
    field: Entity<TextField>,
    activation_count: usize,
}

impl gpui::Render for Gallery {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let client = matches!(
            window.window_decorations(),
            gpui::Decorations::Client { .. }
        );
        let theme = active_theme();
        let header = titlebar_shell()
            .child(
                div()
                    .pl_2()
                    .text_color(color(Role::Body))
                    .child("bd-gui Gallery"),
            )
            .child(drag_spacer(client))
            .child(
                segmented_track()
                    .child(
                        pill("g-tab-0", "Controls", self.tab == 0).on_click(cx.listener(
                            |g, _, _, cx| {
                                g.tab = 0;
                                cx.notify();
                            },
                        )),
                    )
                    .child(
                        pill("g-tab-1", "Icons", self.tab == 1).on_click(cx.listener(
                            |g, _, _, cx| {
                                g.tab = 1;
                                cx.notify();
                            },
                        )),
                    ),
            )
            .child(drag_spacer(client))
            .child(
                segmented_track()
                    .child(
                        pill("th-vesper", "Vesper", theme == DesktopTheme::Vesper).on_click(
                            cx.listener(|_, _, _, cx| {
                                set_theme(DesktopTheme::Vesper);
                                cx.notify();
                            }),
                        ),
                    )
                    .child(
                        pill("th-obsidian", "Obsidian", theme == DesktopTheme::Obsidian).on_click(
                            cx.listener(|_, _, _, cx| {
                                set_theme(DesktopTheme::Obsidian);
                                cx.notify();
                            }),
                        ),
                    )
                    .child(
                        pill("th-dawn", "Dawn", theme == DesktopTheme::Dawn).on_click(cx.listener(
                            |_, _, _, cx| {
                                set_theme(DesktopTheme::Dawn);
                                cx.notify();
                            },
                        )),
                    ),
            );

        let body = if self.tab == 0 {
            col()
                .p_6()
                .gap_4()
                .max_w(px(720.))
                .child(
                    card()
                        .p_4()
                        .flex()
                        .flex_col()
                        .gap_3()
                        .child(section_label("Buttons & Badges"))
                        .child(
                            row()
                                .child(action_button(
                                    "b-pri",
                                    "Count",
                                    ButtonVariant::Primary,
                                    ActionAvailability::Ready,
                                    cx.listener(|g, _, _, cx| {
                                        g.activation_count += 1;
                                        cx.notify();
                                    }),
                                ))
                                .child(action_button(
                                    "b-disabled",
                                    "Disabled",
                                    ButtonVariant::Secondary,
                                    ActionAvailability::Disabled,
                                    cx.listener(|g, _, _, cx| {
                                        g.activation_count += 1000;
                                        cx.notify();
                                    }),
                                ))
                                .child(button_variant(
                                    "b-sec",
                                    "Secondary",
                                    ButtonVariant::Secondary,
                                ))
                                .child(button_variant("b-gh", "Ghost", ButtonVariant::Ghost))
                                .child(button_variant("b-dan", "Danger", ButtonVariant::Danger))
                                .child(
                                    button_variant("b-mod", "Open modal", ButtonVariant::Secondary)
                                        .on_click(cx.listener(|g, _, _, cx| {
                                            g.show_modal = true;
                                            cx.notify();
                                        })),
                                ),
                        )
                        .child(
                            row()
                                .child(badge("0.5.0-dev", true))
                                .child(status_badge("+42", Role::Success))
                                .child(status_badge("-11", Role::Error))
                                .child(status_badge("Modified", Role::Changed))
                                .child(kbd("Ctrl+T"))
                                .child(kbd("Ctrl+S")),
                        ),
                )
                .child(
                    card()
                        .p_4()
                        .flex()
                        .flex_col()
                        .gap_3()
                        .child(section_label("Native text entry and explicit actions"))
                        .child(self.field.clone())
                        .child(format!("Committed: {}", self.field.read(cx).text()))
                        .child(format!("Activations: {}", self.activation_count)),
                )
                .child(
                    card()
                        .p_4()
                        .flex()
                        .flex_col()
                        .gap_3()
                        .child(section_label("Switches, Progress & Banners"))
                        .child(
                            toggle_row("t-motion", "Reduced motion", self.reduced_motion).on_click(
                                cx.listener(|g, _, _, cx| {
                                    g.reduced_motion = !g.reduced_motion;
                                    g.progress = if g.reduced_motion { 0.85 } else { 0.45 };
                                    cx.notify();
                                }),
                            ),
                        )
                        .child(progress_bar(self.progress, Role::Accent))
                        .child(banner(
                            "Live theme switching updates every control, icon, and diff highlight.",
                            Role::Info,
                        )),
                )
        } else {
            let mut grid = div().flex().flex_wrap().gap_3().p_6();
            for (i, icon) in [
                Icon::Menu,
                Icon::Files,
                Icon::PanelLeft,
                Icon::PanelRight,
                Icon::Git,
                Icon::Review,
                Icon::Preview,
                Icon::Mic,
                Icon::Settings,
                Icon::Search,
                Icon::Plus,
                Icon::Minus,
                Icon::Refresh,
                Icon::Expand,
                Icon::Focus,
                Icon::Send,
                Icon::Back,
                Icon::Sparkle,
                Icon::Check,
                Icon::Close,
                Icon::Minimize,
                Icon::Maximize,
                Icon::Restore,
            ]
            .into_iter()
            .enumerate()
            {
                grid = grid.child(icon_button(
                    match i {
                        0 => "ic-0",
                        1 => "ic-1",
                        2 => "ic-2",
                        3 => "ic-3",
                        4 => "ic-4",
                        5 => "ic-5",
                        6 => "ic-6",
                        7 => "ic-7",
                        8 => "ic-8",
                        9 => "ic-9",
                        10 => "ic-10",
                        11 => "ic-11",
                        12 => "ic-12",
                        13 => "ic-13",
                        14 => "ic-14",
                        15 => "ic-15",
                        16 => "ic-16",
                        17 => "ic-17",
                        18 => "ic-18",
                        19 => "ic-19",
                        20 => "ic-20",
                        21 => "ic-21",
                        _ => "ic-22",
                    },
                    icon,
                    "Procedural vector icon",
                    i % 5 == 0,
                ));
            }
            grid
        };

        keyboard_group(div())
            .size_full()
            .flex()
            .flex_col()
            .font_family("Noto Sans")
            .bg(canvas_bg())
            .text_color(color(Role::Body))
            .child(header)
            .child(div().flex_1().flex().justify_center().child(body))
            .when(self.show_modal, |root| {
                root.child(
                    modal_backdrop().child(
                        modal_card("Example modal", 420.)
                            .child("Modal backdrops occlude underlying pointer events.")
                            .child(
                                row().justify_end().child(
                                    button_variant("close-modal", "Close", ButtonVariant::Primary)
                                        .on_click(cx.listener(|g, _, _, cx| {
                                            g.show_modal = false;
                                            cx.notify();
                                        })),
                                ),
                            ),
                    ),
                )
            })
            .children(resize_grips(window))
    }
}

fn main() {
    bd_gui::application().run(|cx: &mut App| {
        cx.on_window_closed(|cx, _| cx.quit()).detach();
        let opening = cx.open_window(
            AppWindowSpec::standard("org.babydragon.gallery")
                .expect("valid app ID")
                .options(cx, None),
            |window, cx| {
                window.set_window_title("bd-gui Gallery");
                cx.new(|cx| {
                    let field = cx.new(|cx| {
                        TextField::new("Example", "Type or paste text…", "", 4096, cx)
                            .expect("valid initial value")
                    });
                    cx.observe(&field, |_, _, cx| cx.notify()).detach();
                    Gallery {
                        tab: 0,
                        reduced_motion: false,
                        show_modal: false,
                        progress: 0.45,
                        field,
                        activation_count: 0,
                    }
                })
            },
        );
        cx.spawn(async move |cx| {
            if opening.await.is_ok() {
                cx.update(|cx| cx.activate(true));
            }
        })
        .detach();
    });
}
