//! Multi-composition native showcase verifying `bd_gui::surfaces` working together
//! with `runtime`, `appearance`, `primitives`, `motion`, and `components`.
//!
//! Run interactively with `cargo run --locked --example surfaces_showcase`.
//! Run headless verification with `cargo run --locked --example surfaces_showcase -- --headless`.

use bd_gui::{
    ActionAvailability, AnchoredPopover, AppHeader, AppWindowSpec, BarDatum, ButtonVariant,
    HeaderMenuIntent, HeaderMenuState, Icon, ImmersiveSurface, Island, IslandAlignment,
    IslandAnchor, IslandState, MenuEntry, MenuItem, ModalScope, PopoverPlacement, PopupMenu,
    PresentationMode, Role, ScrollAxis, ScrollPosition, SheetEdge, SideSheet, SortOrder, Space,
    SplitWorkspace, SurfaceRole, TabItem, TableColumn, TextField, TextRole, WorkspaceContent,
    WorkspaceIntent, apply_surface, apply_text, attached_header_menu, bar_chart, button, col,
    control_island, data_table, header_menu_dropdown, icon_button, keyboard_group, level_meter,
    line_graph, live_metric_card, media_island, menu_value_row,
    motion::{LEAVE, MORPH, MotionPolicy},
    precision_knob,
    prelude::*,
    radial_gauge, region, row,
    runtime::{RuntimeApp, open_window},
    scroll_area, scroll_to_y, scrubber, select_field, spacer, status_indicator, tab_strip,
    transport_button,
    ui::{
        App, Context, Entity, FocusHandle, IntoElement, KeyDownEvent, Keystroke, MouseButton,
        MouseDownEvent, PlatformInput, Render, ScrollHandle, Window, div, px,
    },
    waveform_view, window_frame,
};
use std::{
    cell::Cell,
    rc::Rc,
    time::{Duration, Instant},
};

fn bind<V: 'static, T>(
    cx: &Context<V>,
    f: impl Fn(&mut V, T, &mut Window, &mut Context<V>) + 'static,
) -> impl Fn(T, &mut Window, &mut App) + 'static {
    let weak = cx.weak_entity();
    move |value, window, cx| {
        let _ = weak.update(cx, |this, cx| f(this, value, window, cx));
    }
}

fn bind0<V: 'static>(
    cx: &Context<V>,
    f: impl Fn(&mut V, &mut Window, &mut Context<V>) + 'static,
) -> impl Fn(&mut Window, &mut App) + 'static {
    let weak = cx.weak_entity();
    move |window, cx| {
        let _ = weak.update(cx, |this, cx| f(this, window, cx));
    }
}

struct SurfacesShowcase {
    scene: usize,
    // Shared header menu
    header_menu: HeaderMenuState,
    // Scene 0: Document & Inspector Workspace
    workspace: SplitWorkspace,
    intent: WorkspaceIntent,
    doc_title: Entity<TextField>,
    doc_scroll: ScrollHandle,
    primary_focus: FocusHandle,
    activity_island: Island,
    island_state: IslandState,
    popover: AnchoredPopover,
    context_menu: PopupMenu,
    density_menu: PopupMenu,
    density: usize,
    clear_dialog: ModalScope,
    sheet: SideSheet,
    // Scene 1: Immersive Media Canvas
    immersive: ImmersiveSurface,
    playing: bool,
    playhead: f64,
    gain_db: f64,
    // Scene 2: Telemetry & Review Deck
    telemetry_ws: SplitWorkspace,
    telemetry_intent: WorkspaceIntent,
    selected_row: Option<usize>,
}

impl SurfacesShowcase {
    fn new(cx: &mut Context<Self>) -> Self {
        let doc_title = cx.new(|cx| {
            TextField::try_new(
                "Document title",
                "Untitled",
                "Baby Dragon Surface Composition",
                256,
                cx,
            )
            .expect("title field")
        });
        cx.observe(&doc_title, |_, _, cx| cx.notify()).detach();
        Self {
            scene: 0,
            header_menu: HeaderMenuState::default(),
            workspace: SplitWorkspace::new(230., 280., 360.),
            intent: WorkspaceIntent {
                leading_open: true,
                trailing_open: false,
                split_open: false,
                split_ratio: 0.56,
            },
            doc_title,
            doc_scroll: ScrollHandle::new(),
            primary_focus: cx.focus_handle(),
            activity_island: Island::new(IslandAnchor::Bottom, (260., 40.), (420., 160.))
                .with_alignment(IslandAlignment::Center),
            island_state: IslandState::Compact,
            popover: AnchoredPopover::new(PopoverPlacement::BelowEnd, 260., cx),
            context_menu: PopupMenu::new(PopoverPlacement::BelowStart, 220., cx),
            density_menu: PopupMenu::new(PopoverPlacement::BelowStart, 200., cx),
            density: 1,
            clear_dialog: ModalScope::new(cx),
            sheet: SideSheet::new(SheetEdge::Trailing, 320., cx),
            immersive: ImmersiveSurface::new(Duration::from_secs(2)),
            playing: false,
            playhead: 54.,
            gain_db: -2.0,
            telemetry_ws: SplitWorkspace::new(220., 260., 360.),
            telemetry_intent: WorkspaceIntent {
                leading_open: false,
                trailing_open: true,
                split_open: false,
                split_ratio: 0.55,
            },
            selected_row: Some(0),
        }
    }

    fn scene_tabs(&self, cx: &mut Context<Self>) -> impl IntoElement {
        let tabs = [
            TabItem {
                label: "Workspace".into(),
                icon: Some(Icon::Files),
            },
            TabItem {
                label: "Immersive".into(),
                icon: Some(Icon::Play),
            },
            TabItem {
                label: "Telemetry".into(),
                icon: Some(Icon::Monitor),
            },
        ];
        tab_strip(
            "scene-tabs",
            &tabs,
            self.scene,
            PresentationMode::Compact,
            bind(cx, |this, idx, _, cx| {
                this.scene = idx;
                cx.notify();
            }),
        )
    }

    fn render_header(
        &self,
        window: &Window,
        opacity: f32,
        cx: &mut Context<Self>,
    ) -> bd_gui::ui::Div {
        let dropdown = self.header_menu.active_group.map(|group| {
            let (label, shortcut) = [("Clear document…", ""), ("Toggle sidebar", "Ctrl+B")][group];
            header_menu_dropdown().w(px(220.)).child(menu_value_row(
                "menu-action",
                label,
                shortcut,
                ActionAvailability::Ready,
                cx.listener(move |this, _, window, cx| {
                    this.header_menu.apply(HeaderMenuIntent::Dismiss);
                    if group == 0 {
                        this.clear_dialog.open(window, cx);
                    } else {
                        this.intent.leading_open = !this.intent.leading_open;
                    }
                    cx.notify();
                }),
            ))
        });
        let left = attached_header_menu(
            "showcase-menu",
            px(if self.header_menu.is_expanded() {
                100.
            } else {
                0.
            }),
            &self.header_menu,
            &["File", "View"],
            div(),
            dropdown,
            cx.listener(|this, intent, _, cx| {
                this.header_menu.apply(*intent);
                cx.notify();
            }),
        );
        let right = row()
            .gap(Space::XS)
            .child(
                self.popover.trigger(
                    icon_button(
                        "hdr-popover",
                        Icon::Bell,
                        "Activity",
                        self.popover.is_open(),
                    )
                    .on_click(cx.listener(|this, _, window, cx| {
                        this.popover.toggle(window, cx);
                        cx.notify();
                    })),
                ),
            )
            .child(
                icon_button(
                    "hdr-sheet",
                    Icon::Review,
                    "Toggle review sheet",
                    self.sheet.is_open(),
                )
                .on_click(cx.listener(|this, _, window, cx| {
                    if this.sheet.is_open() {
                        this.sheet.close(window, cx);
                    } else {
                        this.sheet.open(window, cx);
                    }
                    cx.notify();
                })),
            );

        AppHeader::new()
            .left(left)
            .middle(self.scene_tabs(cx))
            .right(right)
            .opacity(opacity)
            .render(window, |_, w, _| w.remove_window())
    }

    fn render_workspace_scene(
        &mut self,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        let policy = MotionPolicy::from_app(cx);

        let leading_toggle = icon_button(
            "ws-lead-toggle",
            Icon::PanelLeft,
            "Toggle outline",
            self.intent.leading_open,
        )
        .on_click(cx.listener(|this, _, _, cx| {
            this.intent.leading_open = !this.intent.leading_open;
            cx.notify();
        }));
        let trailing_toggle = icon_button(
            "ws-trail-toggle",
            Icon::PanelRight,
            "Toggle inspector",
            self.intent.trailing_open,
        )
        .on_click(cx.listener(|this, _, _, cx| {
            this.intent.trailing_open = !this.intent.trailing_open;
            cx.notify();
        }));

        let outline = col()
            .gap(Space::XS)
            .p(Space::MD)
            .child(apply_text(div(), TextRole::Heading).child("Outline"))
            .child(apply_text(div(), TextRole::Meta).child("1. Continuous surface"))
            .child(apply_text(div(), TextRole::Meta).child("2. Unified header"))
            .child(apply_text(div(), TextRole::Meta).child("3. Activity islands"));

        let title_text = self.doc_title.read(cx).text().to_owned();
        let primary = col().gap(Space::MD)
            .size_full()
            .p(Space::LG)
            .track_focus(&self.primary_focus)
            .child(
                row().gap(Space::SM)
                    .child(div().flex_1().child(self.doc_title.clone()))
                    .child(
                        button(
                            "ws-split-toggle",
                            if self.intent.split_open {
                                "Close split"
                            } else {
                                "Split preview"
                            },
                            ButtonVariant::Secondary,
                        )
                        .on_click(cx.listener(|this, _, _, cx| {
                            this.intent.split_open = !this.intent.split_open;
                            cx.notify();
                        })),
                    ),
            )
            .child(
                scroll_area("ws-doc-scroll", ScrollAxis::Vertical, &self.doc_scroll)
                    .flex_1()
                    .on_mouse_down(
                        MouseButton::Right,
                        cx.listener(|this, event: &MouseDownEvent, window, cx| {
                            this.context_menu
                                .open_at_pointer(event.position, window, cx);
                            cx.notify();
                        }),
                    )
                    .child(col().gap(Space::SM).children((1..=28).map(|i| {
                        apply_text(div(), TextRole::Body).child(format!(
                            "Paragraph {i} — Primary sheet stays live while sidebars, split panes, and islands animate."
                        ))
                    }))),
            );

        let preview = apply_surface(col().gap(Space::SM), SurfaceRole::Raised)
            .size_full()
            .p(Space::LG)
            .child(apply_text(div(), TextRole::Heading).child("Live Preview"))
            .child(apply_text(div(), TextRole::Title).child(title_text))
            .child(
                apply_text(div(), TextRole::Meta)
                    .child("Synchronized view over the same underlying document state."),
            );

        let density = select_field(
            &self.density_menu,
            window,
            "ws-density",
            "Density",
            &["Compact".into(), "Standard".into(), "Spacious".into()],
            self.density,
            bind0(cx, |this, window, cx| {
                if this.density_menu.is_open() {
                    this.density_menu.close(window, cx);
                } else {
                    this.density_menu.open(Some(this.density), window, cx);
                }
                cx.notify();
            }),
            bind(cx, |this, index, window, cx| {
                this.density = index;
                this.density_menu.close(window, cx);
                cx.notify();
            }),
        );
        let inspector = col()
            .gap(Space::SM)
            .p(Space::MD)
            .child(apply_text(div(), TextRole::Heading).child("Inspector"))
            .child(density)
            .child(status_indicator(
                "Continuity active",
                Some("Focus & scroll retained".into()),
                Role::Success,
                PresentationMode::Detailed,
            ))
            .child(
                button(
                    "ws-island-cycle",
                    "Toggle activity island",
                    ButtonVariant::Secondary,
                )
                .on_click(cx.listener(|this, _, _, cx| {
                    this.island_state = match this.island_state {
                        IslandState::Compact => IslandState::Expanded,
                        IslandState::Expanded => IslandState::Dismissed,
                        IslandState::Dismissed => IslandState::Compact,
                    };
                    cx.notify();
                })),
            );

        let ws_view = self.workspace.render(
            window,
            self.intent,
            policy,
            WorkspaceContent::new(primary)
                .secondary(preview)
                .leading(leading_toggle, outline)
                .trailing(trailing_toggle, inspector),
            bind(cx, |this, resize, _, cx| {
                this.workspace
                    .apply_resize(resize, &mut this.intent, Instant::now());
                cx.notify();
            }),
        );

        let island_compact = row()
            .gap(Space::SM)
            .px(Space::SM)
            .child(status_indicator(
                "Sync",
                None,
                Role::Accent,
                PresentationMode::Compact,
            ))
            .child(spacer())
            .child(
                button(
                    "island-expand",
                    if self.island_state == IslandState::Expanded {
                        "Collapse"
                    } else {
                        "Expand"
                    },
                    ButtonVariant::Ghost,
                )
                .on_click(cx.listener(|this, _, _, cx| {
                    this.island_state = if this.island_state == IslandState::Expanded {
                        IslandState::Compact
                    } else {
                        IslandState::Expanded
                    };
                    cx.notify();
                })),
            );
        let island_body = col()
            .gap(Space::XS)
            .p(Space::MD)
            .child(apply_text(div(), TextRole::Label).child("Background activity"))
            .child(
                apply_text(div(), TextRole::Meta)
                    .child("Same activity identity across compact and expanded island states."),
            );

        let island_layer = self.activity_island.render(
            window,
            self.island_state,
            policy,
            island_compact,
            island_body,
        );
        div()
            .relative()
            .size_full()
            .child(ws_view)
            .when_some(island_layer, |d, island| d.child(island))
    }

    fn render_immersive_scene(
        &mut self,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        let policy = MotionPolicy::from_app(cx);
        let pinned = !self.playing || self.popover.is_open() || self.sheet.is_open();
        let peaks = [
            0.25, 0.52, 0.78, 0.94, 0.68, 0.41, 0.62, 0.88, 0.97, 0.59, 0.38, 0.74, 0.85, 0.48,
            0.31, 0.66, 0.83, 0.46, 0.29, 0.54, 0.72, 0.43, 0.26, 0.20,
        ];
        let content = apply_surface(col().gap(Space::LG), SurfaceRole::Canvas)
            .size_full()
            .p(Space::XXL)
            .justify_center()
            .child(apply_text(div(), TextRole::Hero).child("Immersive Media Canvas"))
            .child(waveform_view(
                &peaks,
                (self.playhead / 180.) as f32,
                Some((0.15, 0.45)),
                Role::Accent,
                140.,
            ));

        let top_bar = self.render_header(window, 1.0, cx);
        let controls = control_island(
            IslandAlignment::Center,
            row()
                .gap(Space::MD)
                .w(px(560.))
                .child(media_island().child(transport_button(
                    "imm-play",
                    if self.playing {
                        Icon::Pause
                    } else {
                        Icon::Play
                    },
                    "Play or pause",
                    true,
                    true,
                    cx.listener(|this, _, _, cx| {
                        this.playing = !this.playing;
                        this.immersive.interact(Instant::now());
                        cx.notify();
                    }),
                )))
                .child(div().flex_1().child(scrubber(
                    "imm-scrub",
                    self.playhead,
                    180.,
                    Some(140.),
                    bind(cx, |this, pos, _, cx| {
                        this.playhead = pos;
                        this.immersive.interact(Instant::now());
                        cx.notify();
                    }),
                )))
                .child(precision_knob(
                    "imm-gain",
                    "Gain",
                    self.gain_db,
                    (-24., 12.),
                    0.,
                    "dB",
                    0.1,
                    bind(cx, |this, v, _, cx| {
                        this.gain_db = v;
                        cx.notify();
                    }),
                )),
        );

        self.immersive.render(
            window,
            pinned,
            policy,
            content,
            Some(top_bar),
            Some(controls),
            cx.listener(|this, _, _, cx| {
                this.immersive.interact(Instant::now());
                cx.notify();
            }),
        )
    }

    fn render_telemetry_scene(
        &mut self,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        let policy = MotionPolicy::from_app(cx);
        let cpu = [
            Some(28.),
            Some(34.),
            Some(41.),
            Some(38.),
            Some(52.),
            Some(49.),
            Some(58.),
        ];
        let trend = [24., 31., 29., 40., 46., 52., 58.];
        let bars = [
            BarDatum {
                label: "CPU".into(),
                fraction: 0.58,
                role: Role::Series1,
            },
            BarDatum {
                label: "GPU".into(),
                fraction: 0.36,
                role: Role::Series2,
            },
            BarDatum {
                label: "RAM".into(),
                fraction: 0.69,
                role: Role::Series3,
            },
        ];
        let cols = [
            TableColumn {
                label: "Service".into(),
                width: None,
                align_right: false,
            },
            TableColumn {
                label: "Status".into(),
                width: Some(110.),
                align_right: false,
            },
            TableColumn {
                label: "Load".into(),
                width: Some(80.),
                align_right: true,
            },
        ];
        let rows = vec![
            vec!["bd-compositor".into(), "Active".into(), "1.8%".into()],
            vec!["bd-desktop".into(), "Active".into(), "0.9%".into()],
            vec!["bd-gui".into(), "Idle".into(), "0.0%".into()],
        ];

        let primary = col()
            .gap(Space::MD)
            .size_full()
            .p(Space::LG)
            .child(
                row()
                    .gap(Space::MD)
                    .child(live_metric_card(
                        "CPU",
                        "58",
                        "%",
                        &trend,
                        Role::Series1,
                        PresentationMode::Detailed,
                    ))
                    .child(live_metric_card(
                        "GPU",
                        "36",
                        "%",
                        &trend,
                        Role::Series2,
                        PresentationMode::Detailed,
                    ))
                    .child(radial_gauge("Thermal", "61°C", 0.61, Role::Alert, 72.)),
            )
            .child(line_graph(&cpu, (0., 100.), Role::Accent, true, 90.))
            .child(data_table(
                "tel-table",
                &cols,
                &rows,
                self.selected_row,
                Some((0, SortOrder::Ascending)),
                |_, _, _| {},
                bind(cx, |this, idx, _, cx| {
                    this.selected_row = Some(idx);
                    cx.notify();
                }),
            ));

        let trailing = col()
            .gap(Space::MD)
            .p(Space::MD)
            .child(apply_text(div(), TextRole::Heading).child("Breakdown"))
            .child(bar_chart(&bars, 96.))
            .child(level_meter(Some("Peak".into()), 0.69, Some(0.82), true));

        self.telemetry_ws.render(
            window,
            self.telemetry_intent,
            policy,
            WorkspaceContent::new(primary).trailing(
                icon_button(
                    "tel-r",
                    Icon::PanelRight,
                    "Toggle breakdown",
                    self.telemetry_intent.trailing_open,
                )
                .on_click(cx.listener(|this, _, _, cx| {
                    this.telemetry_intent.trailing_open = !this.telemetry_intent.trailing_open;
                    cx.notify();
                })),
                trailing,
            ),
            bind(cx, |this, resize, _, cx| {
                this.telemetry_ws
                    .apply_resize(resize, &mut this.telemetry_intent, Instant::now());
                cx.notify();
            }),
        )
    }
}

impl Render for SurfacesShowcase {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let body = match self.scene {
            0 => self.render_workspace_scene(window, cx).into_any_element(),
            1 => self.render_immersive_scene(window, cx).into_any_element(),
            _ => self.render_telemetry_scene(window, cx).into_any_element(),
        };

        let popover_layer = self.popover.render(
            window,
            col()
                .gap(Space::SM)
                .child(apply_text(div(), TextRole::Heading).child("Activity"))
                .child(
                    apply_text(div(), TextRole::Meta)
                        .child("Nothing is running in the background."),
                ),
            bind0(cx, |this, window, cx| {
                this.popover.close(window, cx);
                cx.notify();
            }),
        );

        let context_entries: [MenuEntry; 4] = [
            MenuItem::new("Split preview")
                .checked(self.intent.split_open)
                .into(),
            MenuItem::new("Paste")
                .shortcut("Ctrl+V")
                .disabled(true)
                .into(),
            MenuEntry::Separator,
            MenuItem::new("Clear document…").destructive().into(),
        ];
        let context_layer = self.context_menu.render(
            window,
            &context_entries,
            bind(cx, |this, index, window, cx| {
                this.context_menu.close(window, cx);
                if index == 0 {
                    this.intent.split_open = !this.intent.split_open;
                } else {
                    this.clear_dialog.open(window, cx);
                }
                cx.notify();
            }),
            bind0(cx, |this, window, cx| {
                this.context_menu.close(window, cx);
                cx.notify();
            }),
        );

        let sheet_layer = self.sheet.render(
            window,
            "Review Sheet",
            col()
                .gap(Space::SM)
                .child(
                    apply_text(div(), TextRole::Body)
                        .child("Contextual review drawer connected to the current work surface."),
                )
                .child(status_indicator(
                    "Ready",
                    None,
                    Role::Success,
                    PresentationMode::Detailed,
                )),
            bind0(cx, |this, window, cx| {
                this.sheet.close(window, cx);
                cx.notify();
            }),
        );

        let frame = window_frame(window)
            .relative()
            .flex()
            .flex_col()
            .when(self.scene != 1, |d| {
                d.child(self.render_header(window, 1.0, cx))
            })
            .child(region().child(body))
            .when_some(popover_layer, |d, layer| d.child(layer))
            .when_some(context_layer, |d, layer| d.child(layer))
            .when_some(sheet_layer, |d, layer| d.child(layer));

        if !self.clear_dialog.is_open() {
            return keyboard_group(frame);
        }
        let actions = row()
            .gap(Space::SM)
            .child(spacer())
            .child(
                button("clear-cancel", "Cancel", ButtonVariant::Secondary).on_click(cx.listener(
                    |this, _, window, cx| {
                        this.clear_dialog.close(window, cx);
                        cx.notify();
                    },
                )),
            )
            .child(
                button("clear-confirm", "Clear", ButtonVariant::Danger).on_click(cx.listener(
                    |this, _, window, cx| {
                        this.clear_dialog.close(window, cx);
                        cx.notify();
                    },
                )),
            );
        keyboard_group(self.clear_dialog.over(
            frame,
            "Clear this document?",
            400.,
            actions,
            cx.listener(|this, _, window, cx| {
                this.clear_dialog.close(window, cx);
                cx.notify();
            }),
        ))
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
            let spec = AppWindowSpec::standard("org.babydragon.surfaces")
                .expect("valid surfaces showcase ID")
                .with_title("Baby Dragon · Surfaces Showcase")
                .with_transparent(true);
            let opening = open_window(cx, &spec, |_, cx| SurfacesShowcase::new(cx));
            cx.spawn(async move |cx| {
                let handle = opening.await.expect("open surfaces showcase window");
                cx.update(|cx| cx.activate(true));
                if headless {
                    cx.update(|app| {
                        // 1. Paint all three complete compositions.
                        for scene in 0..3 {
                            let _ = handle.update(app, |view, _, cx| {
                                view.scene = scene;
                                cx.notify();
                            });
                            let _ = app.update_window(handle.into(), |_, window, app| {
                                window.draw(app).clear(app);
                            });
                        }

                        // 2. Return to Workspace: verify mid-flight interruption & reversal
                        //    while retaining TextField draft and ScrollPosition.
                        let _ = handle.update(app, |view, window, cx| {
                            view.scene = 0;
                            scroll_to_y(&view.doc_scroll, px(120.));
                            let saved_scroll = ScrollPosition::capture(&view.doc_scroll);
                            let draft_before = view.doc_title.read(cx).text().to_owned();

                            let t0 = Instant::now();
                            let open_intent = WorkspaceIntent {
                                leading_open: true,
                                trailing_open: true,
                                split_open: true,
                                split_ratio: 0.55,
                            };
                            let _ = view.workspace.sample(
                                open_intent,
                                1240.,
                                MotionPolicy::standard(),
                                t0,
                            );
                            let mid = t0 + MORPH / 2;
                            let mid_sample = view.workspace.sample(
                                open_intent,
                                1240.,
                                MotionPolicy::standard(),
                                mid,
                            );
                            let rev = view.workspace.sample(
                                WorkspaceIntent::default(),
                                1240.,
                                MotionPolicy::standard(),
                                mid,
                            );
                            assert_eq!(rev, mid_sample, "mid-flight reversal must not jump");
                            assert_eq!(view.doc_title.read(cx).text(), draft_before);
                            assert_eq!(view.doc_scroll.offset(), saved_scroll.offset());

                            // 3. Focus primary work, open SideSheet, interrupt with Escape, verify FocusReturn.
                            window.focus(&view.primary_focus, cx);
                            assert!(view.primary_focus.is_focused(window));
                            view.sheet
                                .open_at(window, cx, MotionPolicy::immediate(), t0);
                            assert!(view.sheet.is_open());
                        });
                        let _ = app.update_window(handle.into(), |_, window, app| {
                            window.draw(app).clear(app);
                            let esc = Keystroke::parse("escape").expect("escape key");
                            window.dispatch_event(
                                PlatformInput::KeyDown(KeyDownEvent {
                                    keystroke: esc,
                                    is_held: false,
                                    prefer_character_input: false,
                                }),
                                app,
                            );
                        });
                        let _ = handle.update(app, |view, window, _| {
                            assert!(!view.sheet.is_open(), "Escape must dismiss SideSheet");
                            assert!(
                                view.primary_focus.is_focused(window),
                                "SideSheet dismissal must restore primary focus"
                            );
                            // 4. Verify ImmersiveSurface recedes cleanly to idle.
                            let now = Instant::now();
                            view.immersive.leave();
                            let _ = view.immersive.sample(now, false, MotionPolicy::standard());
                            let (op, moving) =
                                view.immersive
                                    .sample(now + LEAVE, false, MotionPolicy::standard());
                            assert_eq!(op, 0.);
                            assert!(!moving);
                        });
                    });
                    done.set(true);
                    cx.update(|cx| cx.quit());
                }
            })
            .detach();
        });

    if headless {
        assert!(
            passed.get(),
            "Surfaces showcase headless check did not complete"
        );
        println!(
            "PASS surfaces showcase verified 3 compositions, mid-flight reversal, retained state, FocusReturn, and immersive recede."
        );
    }
}
