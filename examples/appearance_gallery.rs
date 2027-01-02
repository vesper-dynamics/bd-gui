//! Native visual language and component state reference built on `bd_gui::appearance`.
//!
//! Run interactively with `cargo run --locked --example appearance_gallery`.
//! Run headless dark/light verification with `cargo run --locked --example appearance_gallery -- --headless`.

use bd_gui::{
    AppWindowSpec, BorderRole, ButtonVariant, Density, DesktopTheme, Elevation, InteractionState,
    Role, Shape, Space, SurfaceRole, TextRole, active_density, active_theme, apply_elevation,
    apply_state, apply_surface, apply_text, border_style, color, contrast_ratio,
    control_state_style, palette,
    prelude::*,
    runtime::{RuntimeApp, open_window},
    set_density, set_theme, surface_tokens,
    ui::{App, Context, IntoElement, Render, Window, div, px},
};
use std::{cell::Cell, rc::Rc};

struct AppearanceGallery {
    selected_chip: usize,
}

impl AppearanceGallery {
    fn new() -> Self {
        Self { selected_chip: 0 }
    }

    fn header(&self, cx: &mut Context<Self>) -> impl IntoElement {
        let current = active_theme();
        let density = active_density();
        let themes = [
            DesktopTheme::Dragon,
            DesktopTheme::Dark,
            DesktopTheme::Light,
            DesktopTheme::Dawn,
        ];
        apply_surface(div(), SurfaceRole::Content)
            .w_full()
            .px(Space::inset())
            .py(Space::MD)
            .border_b_1()
            .border_color(border_style(BorderRole::Hairline).color)
            .flex()
            .items_center()
            .justify_between()
            .gap(Space::MD)
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap(Space::SM)
                    .child(apply_text(div(), TextRole::Title).child("Appearance Reference"))
                    .child(apply_text(div(), TextRole::Meta).child(format!(
                        "{} · {} · {}",
                        current.label(),
                        if current.is_light() { "Light" } else { "Dark" },
                        density.label()
                    ))),
            )
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap(Space::XS)
                    .children(themes.into_iter().map(|theme| {
                        let state = if current == theme {
                            InteractionState::selected()
                        } else {
                            InteractionState::resting()
                        };
                        apply_state(div(), ButtonVariant::Ghost, state)
                            .id(theme.id())
                            .px(Space::control_x())
                            .py(Space::control_y())
                            .rounded(Shape::md())
                            .child(apply_text(div(), TextRole::Label).child(theme.label()))
                            .on_click(cx.listener(move |_, _, _, cx| {
                                set_theme(theme);
                                cx.notify();
                            }))
                    }))
                    .child(
                        apply_state(div(), ButtonVariant::Secondary, InteractionState::resting())
                            .id("cycle-theme")
                            .px(Space::control_x())
                            .py(Space::control_y())
                            .rounded(Shape::md())
                            .child(apply_text(div(), TextRole::Label).child("Next palette"))
                            .on_click(cx.listener(|_, _, _, cx| {
                                set_theme(active_theme().next());
                                cx.notify();
                            })),
                    )
                    .child(
                        apply_state(div(), ButtonVariant::Secondary, InteractionState::resting())
                            .id("toggle-density")
                            .px(Space::control_x())
                            .py(Space::control_y())
                            .rounded(Shape::md())
                            .child(apply_text(div(), TextRole::Label).child(density.label()))
                            .on_click(cx.listener(|_, _, _, cx| {
                                let next = match active_density() {
                                    Density::Comfortable => Density::Compact,
                                    Density::Compact => Density::Comfortable,
                                };
                                set_density(next);
                                cx.notify();
                            })),
                    ),
            )
    }

    fn surfaces_section(&self) -> impl IntoElement {
        div()
            .flex()
            .flex_col()
            .gap(Space::SM)
            .child(apply_text(div(), TextRole::Heading).child("Surface Hierarchy & Semantic Inks"))
            .child(div().flex().flex_wrap().gap(Space::MD).children(
                SurfaceRole::ALL.into_iter().map(|role| {
                    let tokens = surface_tokens(role);
                    apply_surface(div(), role)
                        .w(px(196.))
                        .p(Space::MD)
                        .rounded(Shape::lg())
                        .flex()
                        .flex_col()
                        .gap(Space::XS)
                        .child(apply_text(div(), TextRole::Label).child(role.label()))
                        .child(
                            apply_text(div(), TextRole::Meta)
                                .text_color(tokens.muted_fg)
                                .child(format!("Elevation: {}", tokens.elevation.label())),
                        )
                }),
            ))
            .child(
                div()
                    .flex()
                    .flex_wrap()
                    .gap(Space::SM)
                    .pt(Space::XS)
                    .children(
                        [
                            ("Body", Role::Body),
                            ("Muted", Role::Muted),
                            ("Accent", Role::Accent),
                            ("Success", Role::Success),
                            ("Alert", Role::Alert),
                            ("Error", Role::Error),
                            ("Disabled", Role::Disabled),
                        ]
                        .into_iter()
                        .map(|(label, role)| {
                            apply_surface(div(), SurfaceRole::Raised)
                                .px(Space::SM)
                                .py(Space::XS)
                                .rounded(Shape::sm())
                                .flex()
                                .items_center()
                                .gap(Space::XS)
                                .child(div().size(px(10.)).rounded(Shape::full()).bg(color(role)))
                                .child(
                                    apply_text(div(), TextRole::Meta)
                                        .text_color(color(role))
                                        .child(label),
                                )
                        }),
                    ),
            )
    }

    fn typography_and_spacing_section(&self) -> impl IntoElement {
        let density = active_density();
        div()
            .flex()
            .flex_wrap()
            .gap(Space::XL)
            .child(
                apply_surface(div(), SurfaceRole::Content)
                    .flex_1()
                    .min_w(px(360.))
                    .p(Space::inset())
                    .rounded(Shape::lg())
                    .flex()
                    .flex_col()
                    .gap(Space::SM)
                    .child(apply_text(div(), TextRole::Heading).child("Typography Hierarchy"))
                    .children(TextRole::ALL.into_iter().map(|role| {
                        div()
                            .flex()
                            .items_baseline()
                            .justify_between()
                            .gap(Space::MD)
                            .child(
                                apply_text(div(), role).child(format!(
                                    "{} — Baby Dragon visual language",
                                    role.label()
                                )),
                            )
                            .child(apply_text(div(), TextRole::Meta).child(role.label()))
                    })),
            )
            .child(
                apply_surface(div(), SurfaceRole::Content)
                    .w(px(340.))
                    .p(Space::inset())
                    .rounded(Shape::lg())
                    .flex()
                    .flex_col()
                    .gap(Space::SM)
                    .child(apply_text(div(), TextRole::Heading).child("Spacing, Shape & Elevation"))
                    .child(apply_text(div(), TextRole::Meta).child(format!(
                        "Density: {} (row {}px, min target {}px)",
                        density.label(),
                        f32::from(density.row_height()) as i32,
                        f32::from(Space::MIN_HIT_TARGET) as i32,
                    )))
                    .child(div().flex().items_center().gap(Space::SM).children(
                        Elevation::ALL.into_iter().map(|elevation| {
                            apply_elevation(
                                div()
                                    .px(Space::SM)
                                    .py(Space::XS)
                                    .rounded(Shape::md())
                                    .bg(palette().raised)
                                    .border_1()
                                    .border_color(border_style(BorderRole::Hairline).color),
                                elevation,
                            )
                            .child(apply_text(div(), TextRole::Meta).child(elevation.label()))
                        }),
                    ))
                    .child(
                        div().flex().items_center().gap(Space::XS).children(
                            [
                                ("xs", Shape::xs()),
                                ("sm", Shape::sm()),
                                ("md", Shape::md()),
                                ("lg", Shape::lg()),
                                ("full", Shape::full()),
                            ]
                            .into_iter()
                            .map(|(name, radius)| {
                                div()
                                    .px(Space::SM)
                                    .py(Space::XS)
                                    .rounded(radius)
                                    .bg(palette().raised)
                                    .border_1()
                                    .border_color(border_style(BorderRole::Subtle).color)
                                    .child(apply_text(div(), TextRole::Meta).child(name))
                            }),
                        ),
                    ),
            )
    }

    fn states_section(&self, cx: &mut Context<Self>) -> impl IntoElement {
        let states = [
            ("Resting", InteractionState::resting()),
            ("Hover", InteractionState::hover()),
            ("Pressed", InteractionState::pressed()),
            ("Selected", InteractionState::selected()),
            ("Focused", InteractionState::focused()),
            ("Sel+Focus", InteractionState::selected_focused()),
            ("Disabled", InteractionState::disabled()),
        ];
        apply_surface(div(), SurfaceRole::Content)
            .w_full()
            .p(Space::inset())
            .rounded(Shape::lg())
            .flex()
            .flex_col()
            .gap(Space::MD)
            .child(
                div()
                    .flex()
                    .items_center()
                    .justify_between()
                    .child(apply_text(div(), TextRole::Heading).child("Component State Matrix"))
                    .child(
                        div().flex().items_center().gap(Space::XS).children(
                            ["Overview", "Details", "History"]
                                .into_iter()
                                .enumerate()
                                .map(|(idx, label)| {
                                    let state = if self.selected_chip == idx {
                                        InteractionState::selected()
                                    } else {
                                        InteractionState::resting()
                                    };
                                    apply_state(div(), ButtonVariant::Ghost, state)
                                        .id(("demo-chip", idx))
                                        .px(Space::control_x())
                                        .py(Space::control_y())
                                        .rounded(Shape::md())
                                        .child(apply_text(div(), TextRole::Label).child(label))
                                        .on_click(cx.listener(move |this, _, _, cx| {
                                            this.selected_chip = idx;
                                            cx.notify();
                                        }))
                                }),
                        ),
                    ),
            )
            .children(ButtonVariant::ALL.into_iter().map(|tone| {
                div()
                    .flex()
                    .items_center()
                    .gap(Space::SM)
                    .child(
                        apply_text(div(), TextRole::Meta)
                            .w(px(76.))
                            .child(tone.label()),
                    )
                    .children(states.into_iter().map(|(label, state)| {
                        apply_state(div(), tone, state)
                            .h(active_density().row_height())
                            .px(Space::control_x())
                            .rounded(Shape::md())
                            .flex()
                            .items_center()
                            .justify_center()
                            .child(label)
                    }))
            }))
    }
}

impl Render for AppearanceGallery {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        apply_surface(div(), SurfaceRole::Canvas)
            .size_full()
            .flex()
            .flex_col()
            .child(self.header(cx))
            .child(
                div()
                    .id("appearance-scroll")
                    .flex_1()
                    .min_h(px(0.))
                    .overflow_y_scroll()
                    .p(Space::XL)
                    .flex()
                    .flex_col()
                    .gap(Space::section())
                    .child(self.surfaces_section())
                    .child(self.typography_and_spacing_section())
                    .child(self.states_section(cx)),
            )
    }
}

fn verify_active_theme_contrast() {
    let theme = active_theme();
    let p = palette();
    for role in SurfaceRole::ALL {
        let tokens = surface_tokens(role);
        assert!(
            contrast_ratio(tokens.fg, tokens.bg) >= 4.5,
            "{theme:?} {role:?} failed text contrast"
        );
    }
    for tone in ButtonVariant::ALL {
        for state in [
            InteractionState::resting(),
            InteractionState::hover(),
            InteractionState::pressed(),
            InteractionState::selected(),
            InteractionState::selected_focused(),
        ] {
            let style = control_state_style(tone, state);
            let bg = if style.bg.a < 0.5 { p.panel } else { style.bg };
            assert!(
                contrast_ratio(style.fg, bg) >= 4.5,
                "{theme:?} {tone:?} {state:?} failed control contrast"
            );
        }
    }
}

fn main() {
    let headless = std::env::args().any(|arg| arg == "--headless");
    let passed = Rc::new(Cell::new(false));
    let done = passed.clone();

    RuntimeApp::new()
        .with_headless(headless)
        .with_theme_sync(!headless)
        .run(move |cx: &mut App| {
            let spec = AppWindowSpec::standard("org.babydragon.appearance")
                .expect("valid appearance gallery ID")
                .with_title("Baby Dragon · Appearance Reference");
            let opening = open_window(cx, &spec, |_, _| AppearanceGallery::new());
            cx.spawn(async move |cx| {
                let handle = opening.await.expect("open appearance gallery window");
                cx.update(|cx| cx.activate(true));
                if headless {
                    let matrix = [
                        (DesktopTheme::Dragon, Density::Comfortable),
                        (DesktopTheme::Dark, Density::Compact),
                        (DesktopTheme::Light, Density::Comfortable),
                        (DesktopTheme::Dawn, Density::Compact),
                    ];
                    for (theme, density) in matrix {
                        cx.update(|app| {
                            set_theme(theme);
                            set_density(density);
                            verify_active_theme_contrast();
                            let _ = app.update_window(handle.into(), |_, window, app| {
                                window.draw(app).clear(app);
                            });
                        });
                    }
                    done.set(true);
                    cx.update(|cx| cx.quit());
                }
            })
            .detach();
        });

    if headless {
        assert!(passed.get(), "Appearance headless check did not complete");
        println!(
            "PASS appearance reference painted in dark (Dragon, Dark) and light (Light, Dawn) themes."
        );
    }
}
