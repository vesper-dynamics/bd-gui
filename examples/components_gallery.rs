//! Native showcase and headless verification covering all seven `bd_gui::components` families.
//!
//! Run interactively with `cargo run --locked --example components_gallery`.
//! Run headless verification with `cargo run --locked --example components_gallery -- --headless`.

use bd_gui::{
    AppWindowSpec, Axis, BarDatum, ButtonVariant, ColorSwatch, Icon, ModalScope, PaletteItem,
    PopoverPlacement, PopupMenu, PresentationMode, Role, ScrollbarState, Shape, SortOrder, Space,
    SurfaceRole, TabItem, TableColumn, TextField, TextRole, ThumbnailSlot, TimelineIntent,
    TimelineMarker, TimelineView, TrackIntent, action_palette, alert_banner, apply_surface,
    apply_text, badge, bar_chart, bar_gauge, breadcrumbs, button, checkbox_row, col, color,
    color_picker, confirm_dialog, data_table, empty_state, icon_button, keyboard_group,
    labelled_progress, level_meter, line_graph, live_metric_card, media_island, numeric_input,
    pagination, precision_knob,
    prelude::*,
    radial_gauge, radio_option, range_slider, region, row,
    runtime::{RuntimeApp, open_window},
    scrollbar, scrubber, search_bar, segmented_control, select_field, slider, spacer,
    status_indicator, switch_control, tab_strip, thumb_geometry, timeline, toggle_row, toolbar,
    toolbar_divider, tooltip_card, track_header, transport_button, tree_row,
    ui::{
        App, Context, Entity, IntoElement, Modifiers, PlatformInput, Render, ScrollDelta,
        ScrollEvent, ScrollHandle, TouchPhase, UniformListScrollHandle, Window, div, point, px,
        rgb,
    },
    virtual_data_table, virtual_grid, virtual_thumbnail_strip, waveform_view,
};
use std::{cell::Cell, rc::Rc};

const CATEGORIES: [&str; 7] = [
    "Actions",
    "Inputs",
    "Navigation",
    "Collections",
    "Feedback",
    "Monitoring",
    "Media",
];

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

fn bind2<V: 'static, A, B>(
    cx: &Context<V>,
    f: impl Fn(&mut V, A, B, &mut Window, &mut Context<V>) + 'static,
) -> impl Fn(A, B, &mut Window, &mut App) + 'static {
    let weak = cx.weak_entity();
    move |a, b, window, cx| {
        let _ = weak.update(cx, |this, cx| f(this, a, b, window, cx));
    }
}

struct ComponentsGallery {
    category: usize,
    mode: PresentationMode,
    switch_on: bool,
    segment: usize,
    format: usize,
    format_menu: PopupMenu,
    search_field: Entity<TextField>,
    numeric_val: f64,
    checked: bool,
    radio_idx: usize,
    slider_val: u8,
    range_start: f32,
    range_end: f32,
    swatch_idx: usize,
    active_tab: usize,
    crumb_idx: usize,
    palette_idx: usize,
    page: usize,
    tree_expanded: bool,
    tree_selected: usize,
    table_selected: Option<usize>,
    table_sort: Option<(usize, SortOrder)>,
    virtual_table_scroll: UniformListScrollHandle,
    virtual_table_bar: ScrollbarState,
    virtual_table_selected: Option<usize>,
    virtual_grid_scroll: UniformListScrollHandle,
    virtual_grid_bar: ScrollbarState,
    dual_scroll: ScrollHandle,
    dual_vbar: ScrollbarState,
    dual_hbar: ScrollbarState,
    dense_samples: Vec<Option<f64>>,
    dense_peaks: Vec<f32>,
    thumb_slots: Vec<ThumbnailSlot>,
    thumb_scroll: ScrollHandle,
    thumb_hbar: ScrollbarState,
    modal: ModalScope,
    confirmed: bool,
    playing: bool,
    playhead: f64,
    zoom: f64,
    track_muted: bool,
    track_solo: bool,
    track_armed: bool,
    active_thumb: Option<usize>,
    gain_db: f64,
}

impl ComponentsGallery {
    fn new(cx: &mut Context<Self>) -> Self {
        let search_field = cx.new(|cx| {
            TextField::try_new("Search", "Filter components…", "", 128, cx).expect("search field")
        });
        cx.observe(&search_field, |_, _, cx| cx.notify()).detach();
        let dense_samples: Vec<Option<f64>> = (0..50_000)
            .map(|i| {
                if (24_000..25_000).contains(&i) {
                    None
                } else {
                    let t = i as f64 * 0.004;
                    Some((50. + 32. * t.sin() + 12. * (t * 3.7).cos()).clamp(4., 98.))
                }
            })
            .collect();
        let dense_peaks: Vec<f32> = (0..50_000)
            .map(|i| {
                let t = i as f32 * 0.015;
                (0.18 + 0.72 * (t.sin().abs() * (t * 0.13).cos().abs())).clamp(0.05, 1.)
            })
            .collect();
        let thumb_slots: Vec<ThumbnailSlot> = (0..120)
            .map(|i| ThumbnailSlot {
                label: bd_gui::format_timecode((i * 15) as f64).into(),
                image: None,
            })
            .collect();
        Self {
            category: 0,
            mode: PresentationMode::Detailed,
            switch_on: true,
            segment: 0,
            format: 0,
            format_menu: PopupMenu::new(PopoverPlacement::BelowStart, 180., cx),
            search_field,
            numeric_val: 48.,
            checked: true,
            radio_idx: 0,
            slider_val: 65,
            range_start: 0.2,
            range_end: 0.78,
            swatch_idx: 0,
            active_tab: 0,
            crumb_idx: 2,
            palette_idx: 0,
            page: 2,
            tree_expanded: true,
            tree_selected: 0,
            table_selected: Some(0),
            table_sort: Some((0, SortOrder::Ascending)),
            virtual_table_scroll: UniformListScrollHandle::new(),
            virtual_table_bar: ScrollbarState::new(),
            virtual_table_selected: Some(42),
            virtual_grid_scroll: UniformListScrollHandle::new(),
            virtual_grid_bar: ScrollbarState::new(),
            dual_scroll: ScrollHandle::new(),
            dual_vbar: ScrollbarState::new(),
            dual_hbar: ScrollbarState::new(),
            dense_samples,
            dense_peaks,
            thumb_slots,
            thumb_scroll: ScrollHandle::new(),
            thumb_hbar: ScrollbarState::new(),
            modal: ModalScope::new(cx),
            confirmed: false,
            playing: false,
            playhead: 42.0,
            zoom: 1.5,
            track_muted: false,
            track_solo: false,
            track_armed: true,
            active_thumb: Some(1),
            gain_db: -3.5,
        }
    }

    fn render_actions(&self, cx: &mut Context<Self>) -> impl IntoElement {
        apply_surface(col().gap(Space::MD), SurfaceRole::Content)
            .p(Space::LG)
            .rounded(Shape::lg())
            .child(apply_text(div(), TextRole::Heading).child("Actions & Toolbars"))
            .child(
                toolbar(self.mode)
                    .bg(color(Role::Raised))
                    .child(button("act-primary", "Primary", ButtonVariant::Primary))
                    .child(button(
                        "act-secondary",
                        "Secondary",
                        ButtonVariant::Secondary,
                    ))
                    .child(button("act-ghost", "Ghost", ButtonVariant::Ghost))
                    .child(button("act-danger", "Delete", ButtonVariant::Danger))
                    .child(toolbar_divider())
                    .child(icon_button("act-search", Icon::Search, "Search", false))
                    .child(icon_button(
                        "act-settings",
                        Icon::Settings,
                        "Settings",
                        true,
                    )),
            )
            .child(
                row()
                    .gap(Space::LG)
                    .child(switch_control(
                        "act-switch",
                        "Live preview",
                        self.switch_on,
                        bind(cx, |this, next, _, cx| {
                            this.switch_on = next;
                            cx.notify();
                        }),
                    ))
                    .child(segmented_control(
                        "act-seg",
                        &["Day", "Week", "Month"],
                        self.segment,
                        self.mode,
                        bind(cx, |this, idx, _, cx| {
                            this.segment = idx;
                            cx.notify();
                        }),
                    )),
            )
            .child(
                toggle_row(
                    "act-toggle-row",
                    "Enable hardware acceleration",
                    self.switch_on,
                )
                .on_click(cx.listener(|this, _, _, cx| {
                    this.switch_on = !this.switch_on;
                    cx.notify();
                })),
            )
    }

    fn render_inputs(&self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let query_non_empty = !self.search_field.read(cx).text().is_empty();
        let swatches = [
            ColorSwatch {
                name: "Dragon Red",
                color: rgb(0xec737d).into(),
            },
            ColorSwatch {
                name: "Aurora Mint",
                color: rgb(0x8bd9ae).into(),
            },
            ColorSwatch {
                name: "Amber Gold",
                color: rgb(0xeab873).into(),
            },
            ColorSwatch {
                name: "Ocean Blue",
                color: rgb(0x8bb8ff).into(),
            },
        ];
        apply_surface(col().gap(Space::MD), SurfaceRole::Content)
            .p(Space::LG)
            .rounded(Shape::lg())
            .child(apply_text(div(), TextRole::Heading).child("Inputs & Pickers"))
            .child(search_bar(
                "inp-search",
                self.search_field.clone(),
                query_non_empty,
                bind0(cx, |this, _, cx| {
                    let _ = this.search_field.update(cx, |f, cx| f.set_text("", cx));
                }),
            ))
            .child(
                row()
                    .gap(Space::LG)
                    .child(numeric_input(
                        "inp-num",
                        "Sample rate",
                        self.numeric_val,
                        (8., 192.),
                        8.,
                        "kHz",
                        bind(cx, |this, val, _, cx| {
                            this.numeric_val = val;
                            cx.notify();
                        }),
                    ))
                    .child(select_field(
                        &self.format_menu,
                        window,
                        "inp-select",
                        "Format",
                        &["FLAC 24-bit".into(), "WAV 24-bit".into(), "Opus".into()],
                        self.format,
                        bind0(cx, |this, window, cx| {
                            if this.format_menu.is_open() {
                                this.format_menu.close(window, cx);
                            } else {
                                this.format_menu.open(Some(this.format), window, cx);
                            }
                            cx.notify();
                        }),
                        bind(cx, |this, index, window, cx| {
                            this.format = index;
                            this.format_menu.close(window, cx);
                            cx.notify();
                        }),
                    ))
                    .child(color_picker(
                        "inp-color",
                        &swatches,
                        self.swatch_idx,
                        bind(cx, |this, idx, _, cx| {
                            this.swatch_idx = idx;
                            cx.notify();
                        }),
                    )),
            )
            .child(
                row()
                    .gap(Space::LG)
                    .child(checkbox_row(
                        "inp-check",
                        "Normalize loudness",
                        self.checked,
                        bind(cx, |this, next, _, cx| {
                            this.checked = next;
                            cx.notify();
                        }),
                    ))
                    .child(radio_option(
                        "inp-radio-0",
                        "Stereo",
                        self.radio_idx == 0,
                        bind0(cx, |this, _, cx| {
                            this.radio_idx = 0;
                            cx.notify();
                        }),
                    ))
                    .child(radio_option(
                        "inp-radio-1",
                        "Mono",
                        self.radio_idx == 1,
                        bind0(cx, |this, _, cx| {
                            this.radio_idx = 1;
                            cx.notify();
                        }),
                    )),
            )
            .child(
                slider("inp-slider", "Output gain", self.slider_val, 0..=100).on_change(bind(
                    cx,
                    |this, v, _, cx| {
                        this.slider_val = v;
                        cx.notify();
                    },
                )),
            )
            .child(range_slider(
                "inp-range",
                "Trim window",
                self.range_start,
                self.range_end,
                bind2(cx, |this, s, e, _, cx| {
                    this.range_start = s;
                    this.range_end = e;
                    cx.notify();
                }),
            ))
    }

    fn render_navigation(&self, cx: &mut Context<Self>) -> impl IntoElement {
        let tabs = [
            TabItem {
                label: "Overview".into(),
                icon: Some(Icon::Apps),
            },
            TabItem {
                label: "Files".into(),
                icon: Some(Icon::Files),
            },
            TabItem {
                label: "Changes".into(),
                icon: Some(Icon::Git),
            },
        ];
        let crumbs: Vec<_> = ["workspace", "bd-gui", "src", "components"]
            .into_iter()
            .take(self.crumb_idx + 1)
            .map(Into::into)
            .collect();
        let palette_items = [
            PaletteItem {
                label: "Open file…".into(),
                detail: Some("Workspace".into()),
                shortcut: Some("Ctrl+O".into()),
                enabled: true,
            },
            PaletteItem {
                label: "Toggle inspector".into(),
                detail: Some("View".into()),
                shortcut: Some("Ctrl+I".into()),
                enabled: true,
            },
            PaletteItem {
                label: "Export archive".into(),
                detail: Some("Unavailable while empty".into()),
                shortcut: None,
                enabled: false,
            },
        ];
        apply_surface(col().gap(Space::MD), SurfaceRole::Content)
            .p(Space::LG)
            .rounded(Shape::lg())
            .child(apply_text(div(), TextRole::Heading).child("Navigation"))
            .child(tab_strip(
                "nav-tabs",
                &tabs,
                self.active_tab,
                self.mode,
                bind(cx, |this, idx, _, cx| {
                    this.active_tab = idx;
                    cx.notify();
                }),
            ))
            .child(breadcrumbs(
                "nav-crumbs",
                &crumbs,
                bind(cx, |this, idx, _, cx| {
                    this.crumb_idx = idx;
                    cx.notify();
                }),
            ))
            .child(action_palette(
                "nav-palette",
                &palette_items,
                self.palette_idx,
                bind(cx, |this, idx, _, cx| {
                    this.palette_idx = idx;
                    cx.notify();
                }),
            ))
            .child(pagination(
                "nav-pages",
                self.page,
                5,
                bind(cx, |this, p, _, cx| {
                    this.page = p;
                    cx.notify();
                }),
            ))
    }

    fn render_collections(&self, cx: &mut Context<Self>) -> impl IntoElement {
        let cols = [
            TableColumn {
                label: "Component".into(),
                width: None,
                align_right: false,
            },
            TableColumn {
                label: "Area".into(),
                width: Some(120.),
                align_right: false,
            },
            TableColumn {
                label: "Latency".into(),
                width: Some(90.),
                align_right: true,
            },
        ];
        let rows = vec![
            vec!["WorkSurface".into(), "surfaces".into(), "0.4 ms".into()],
            vec!["Timeline".into(), "media".into(), "0.7 ms".into()],
            vec!["LineGraph".into(), "monitoring".into(), "0.5 ms".into()],
        ];
        col().gap(Space::MD)
            .child(
                apply_surface(col().gap(Space::XS), SurfaceRole::Content)
                    .p(Space::MD)
                    .rounded(Shape::lg())
                    .child(apply_text(div(), TextRole::Heading).child("Tree & Table"))
                    .child(tree_row(
                        "tree-root",
                        0,
                        "bd-gui",
                        self.tree_expanded,
                        true,
                        self.tree_selected == 0,
                        bind0(cx, |this, _, cx| {
                            this.tree_expanded = !this.tree_expanded;
                            cx.notify();
                        }),
                        bind0(cx, |this, _, cx| {
                            this.tree_selected = 0;
                            cx.notify();
                        }),
                    ))
                    .when(self.tree_expanded, |d| {
                        d.child(tree_row(
                            "tree-child",
                            1,
                            "components/media.rs",
                            false,
                            false,
                            self.tree_selected == 1,
                            |_, _| {},
                            bind0(cx, |this, _, cx| {
                                this.tree_selected = 1;
                                cx.notify();
                            }),
                        ))
                    }),
            )
            .child(data_table(
                "col-table",
                &cols,
                &rows,
                self.table_selected,
                self.table_sort,
                bind(cx, |this, col, _, cx| {
                    let order = match this.table_sort {
                        Some((c, SortOrder::Ascending)) if c == col => SortOrder::Descending,
                        _ => SortOrder::Ascending,
                    };
                    this.table_sort = Some((col, order));
                    cx.notify();
                }),
                bind(cx, |this, row, _, cx| {
                    this.table_selected = Some(row);
                    cx.notify();
                }),
            ))
            .child(
                div().w_full().h(px(196.)).child(virtual_data_table(
                    "col-vtable",
                    cols.to_vec(),
                    10_000,
                    |row_idx| {
                        vec![
                            format!("Row #{row_idx:05}").into(),
                            if row_idx % 2 == 0 {
                                "components".into()
                            } else {
                                "surfaces".into()
                            },
                            format!("{:.1} ms", (row_idx % 17) as f32 * 0.1 + 0.2).into(),
                        ]
                    },
                    self.virtual_table_selected,
                    self.table_sort,
                    self.virtual_table_scroll.clone(),
                    self.virtual_table_bar.clone(),
                    bind(cx, |this, col, _, cx| {
                        let order = match this.table_sort {
                            Some((c, SortOrder::Ascending)) if c == col => SortOrder::Descending,
                            _ => SortOrder::Ascending,
                        };
                        this.table_sort = Some((col, order));
                        cx.notify();
                    }),
                    bind(cx, |this, row, _, cx| {
                        this.virtual_table_selected = Some(row);
                        cx.notify();
                    }),
                    cx,
                )),
            )
            .child(
                div().w_full().h(px(150.)).child(virtual_grid(
                    "col-vgrid",
                    240,
                    4,
                    Space::SM,
                    self.virtual_grid_scroll.clone(),
                    self.virtual_grid_bar.clone(),
                    |idx, _, _| {
                        apply_surface(div(), SurfaceRole::Raised)
                            .h(px(44.))
                            .p(Space::SM)
                            .rounded(Shape::md())
                            .child(apply_text(div(), TextRole::Label).child(format!("Tile #{idx}")))
                    },
                    cx,
                )),
            )
            .child(
                apply_surface(div(), SurfaceRole::Content)
                    .rounded(Shape::lg())
                    .w_full()
                    .h(px(150.))
                    .flex()
                    .flex_col()
                    .overflow_hidden()
                    .child(
                        div()
                            .flex_1()
                            .min_h(px(0.))
                            .w_full()
                            .flex()
                            .child(
                                div()
                                    .id("dual-scroll-viewport")
                                    .flex_1()
                                    .min_w(px(0.))
                                    .h_full()
                                    .overflow_scroll()
                                    .track_scroll(&self.dual_scroll)
                                    .child(
                                        div().w(px(1400.)).h(px(640.)).p(Space::MD).child(
                                            apply_text(div(), TextRole::Label).child(
                                                "2D scrollable canvas (1400 × 640) synced with vertical and horizontal scrollbars",
                                            ),
                                        ),
                                    ),
                            )
                            .child(scrollbar(
"dual-vbar",
&self.dual_scroll,
                                Axis::Vertical,
                                self.dual_vbar.clone(),
                                cx,
                            )),
                    )
                    .child(scrollbar(
"dual-hbar",
&self.dual_scroll,
                        Axis::Horizontal,
                        self.dual_hbar.clone(),
                        cx,
                    )),
            )
    }

    fn render_feedback(&self, cx: &mut Context<Self>) -> impl IntoElement {
        apply_surface(col().gap(Space::MD), SurfaceRole::Content)
            .p(Space::LG)
            .rounded(Shape::lg())
            .child(apply_text(div(), TextRole::Heading).child("Feedback & Status"))
            .child(
                row()
                    .gap(Space::SM)
                    .child(status_indicator(
                        "Connected",
                        Some("12 ms".into()),
                        Role::Success,
                        self.mode,
                    ))
                    .child(status_indicator(
                        "Syncing",
                        Some("3 pending".into()),
                        Role::Alert,
                        self.mode,
                    ))
                    .child(badge("v0.5", true))
                    .child(tooltip_card("Shared tooltip surface")),
            )
            .child(labelled_progress(
                "fb-progress",
                "Indexing workspace",
                0.64,
                Role::Accent,
            ))
            .child(alert_banner(
                "Export ready for review",
                "Confirm target path before writing.",
                Role::Alert,
                Some("Review…"),
                Some(bind0(cx, |this, window, cx| {
                    this.modal.open(window, cx);
                    cx.notify();
                })),
            ))
            .child(empty_state("No pending alerts"))
    }

    fn render_monitoring(&self) -> impl IntoElement {
        let trend = [18., 24., 21., 35., 42., 39., 51., 48.];
        let bars = [
            BarDatum {
                label: "CPU".into(),
                fraction: 0.58,
                role: Role::Series1,
            },
            BarDatum {
                label: "GPU".into(),
                fraction: 0.41,
                role: Role::Series2,
            },
            BarDatum {
                label: "RAM".into(),
                fraction: 0.72,
                role: Role::Series3,
            },
            BarDatum {
                label: "I/O".into(),
                fraction: 0.24,
                role: Role::Series4,
            },
        ];
        col()
            .gap(Space::MD)
            .child(
                row()
                    .gap(Space::MD)
                    .child(live_metric_card(
                        "CPU",
                        "58",
                        "%",
                        &trend,
                        Role::Series1,
                        self.mode,
                    ))
                    .child(live_metric_card(
                        "Memory",
                        "11.4",
                        " GiB",
                        &trend,
                        Role::Series2,
                        self.mode,
                    ))
                    .child(radial_gauge("Thermal", "62°C", 0.62, Role::Alert, 76.)),
            )
            .child(
                apply_surface(col().gap(Space::SM), SurfaceRole::Content)
                    .p(Space::MD)
                    .rounded(Shape::lg())
                    .child(apply_text(div(), TextRole::Heading).child("Area Graph & Bar Chart"))
                    .child(line_graph(
                        &self.dense_samples,
                        (0., 100.),
                        Role::Accent,
                        true,
                        96.,
                    ))
                    .child(bar_gauge("Disk bandwidth", "420 MB/s", 0.42, Role::Success))
                    .child(bar_chart(&bars, 96.))
                    .child(level_meter(Some("Peak".into()), 0.76, Some(0.89), true)),
            )
    }

    fn render_media(&self, cx: &mut Context<Self>) -> impl IntoElement {
        let view = TimelineView {
            duration: 180.,
            playhead: self.playhead,
            view_start: 0.,
            zoom: self.zoom,
        };
        let markers = [
            TimelineMarker {
                seconds: 24.,
                label: "Intro".into(),
                role: Role::Accent,
            },
            TimelineMarker {
                seconds: 78.,
                label: "Chorus".into(),
                role: Role::Success,
            },
        ];
        apply_surface(col().gap(Space::MD), SurfaceRole::Content)
            .p(Space::LG)
            .rounded(Shape::lg())
            .child(
                row()
                    .gap(Space::MD)
                    .child(apply_text(div(), TextRole::Heading).child("Production & Media"))
                    .child(spacer())
                    .child(media_island().child(transport_button(
                        "media-play",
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
                            cx.notify();
                        }),
                    ))),
            )
            .child(scrubber(
                "media-scrub",
                self.playhead,
                180.,
                Some(128.),
                bind(cx, |this, pos, _, cx| {
                    this.playhead = pos;
                    cx.notify();
                }),
            ))
            .child(timeline(
                "media-timeline",
                view,
                &markers,
                Some((24., 78.)),
                bind(cx, |this, intent, _, cx| {
                    match intent {
                        TimelineIntent::Seek(t) => this.playhead = t,
                        TimelineIntent::Zoom(z) => this.zoom = z,
                        TimelineIntent::SelectMarker(idx) => {
                            this.playhead = if idx == 0 { 24. } else { 78. };
                        }
                    }
                    cx.notify();
                }),
            ))
            .child(waveform_view(
                &self.dense_peaks,
                (self.playhead / 180.) as f32,
                Some((24. / 180., 78. / 180.)),
                Role::Accent,
                56.,
            ))
            .child(
                row()
                    .gap(Space::MD)
                    .child(div().flex_1().child(track_header(
                        "media-track-0",
                        "Master Mix",
                        self.track_armed,
                        self.track_muted,
                        self.track_solo,
                        0.74,
                        self.mode,
                        bind(cx, |this, intent, _, cx| {
                            match intent {
                                TrackIntent::ToggleMute => this.track_muted = !this.track_muted,
                                TrackIntent::ToggleSolo => this.track_solo = !this.track_solo,
                                TrackIntent::ToggleArm => this.track_armed = !this.track_armed,
                            }
                            cx.notify();
                        }),
                    )))
                    .child(precision_knob(
                        "media-gain",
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
            )
            .child(
                col()
                    .gap(Space::XXS)
                    .child(virtual_thumbnail_strip(
                        "media-vthumbs",
                        "media-thumb",
                        &self.thumb_slots,
                        self.active_thumb,
                        48.,
                        self.thumb_scroll.clone(),
                        bind(cx, |this, idx, _, cx| {
                            this.active_thumb = Some(idx);
                            cx.notify();
                        }),
                    ))
                    .child(scrollbar(
                        "media-thumb-hbar",
                        &self.thumb_scroll,
                        Axis::Horizontal,
                        self.thumb_hbar.clone(),
                        cx,
                    )),
            )
    }
}

impl Render for ComponentsGallery {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        if self.modal.is_open() {
            return self
                .modal
                .dialog(
                    "Confirm export",
                    420.,
                    confirm_dialog(
                        "Write synthetic review output to the selected target?",
                        "Confirm",
                        ButtonVariant::Primary,
                        bind0(cx, |this, window, cx| {
                            this.modal.close(window, cx);
                            cx.notify();
                        }),
                        bind0(cx, |this, window, cx| {
                            this.confirmed = true;
                            this.modal.close(window, cx);
                            cx.notify();
                        }),
                    ),
                    cx.listener(|this, _, window, cx| {
                        this.modal.close(window, cx);
                        cx.notify();
                    }),
                )
                .into_any_element();
        }

        let category_tabs: Vec<TabItem> = CATEGORIES
            .iter()
            .map(|&label| TabItem {
                label: label.into(),
                icon: None,
            })
            .collect();

        let body = match self.category {
            0 => self.render_actions(cx).into_any_element(),
            1 => self.render_inputs(window, cx).into_any_element(),
            2 => self.render_navigation(cx).into_any_element(),
            3 => self.render_collections(cx).into_any_element(),
            4 => self.render_feedback(cx).into_any_element(),
            5 => self.render_monitoring().into_any_element(),
            _ => self.render_media(cx).into_any_element(),
        };

        keyboard_group(
            apply_surface(region(), SurfaceRole::Canvas)
                .size_full()
                .p(Space::XL)
                .gap(Space::MD)
                .child(
                    row()
                        .gap(Space::SM)
                        .child(apply_text(div(), TextRole::Title).child("Components Catalogue"))
                        .child(spacer())
                        .child(segmented_control(
                            "cat-mode",
                            &["Compact", "Detailed"],
                            usize::from(self.mode == PresentationMode::Detailed),
                            PresentationMode::Compact,
                            bind(cx, |this, idx, _, cx| {
                                this.mode = if idx == 0 {
                                    PresentationMode::Compact
                                } else {
                                    PresentationMode::Detailed
                                };
                                cx.notify();
                            }),
                        )),
                )
                .child(tab_strip(
                    "cat-tabs",
                    &category_tabs,
                    self.category,
                    self.mode,
                    bind(cx, |this, idx, _, cx| {
                        this.category = idx;
                        cx.notify();
                    }),
                ))
                .child(
                    div()
                        .id("components-scroll")
                        .flex_1()
                        .min_h(px(0.))
                        .overflow_y_scroll()
                        .child(body),
                ),
        )
        .into_any_element()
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
            let spec = AppWindowSpec::standard("org.babydragon.components")
                .expect("valid components gallery ID")
                .with_title("Baby Dragon · Components Catalogue");
            let opening = open_window(cx, &spec, |_, cx| ComponentsGallery::new(cx));
            cx.spawn(async move |cx| {
                let handle = opening.await.expect("open components gallery window");
                cx.update(|cx| cx.activate(true));
                if headless {
                    cx.update(|app| {
                        // 1. Paint all 7 families (including 10k virtual table, 240-tile
                        //    virtual grid, 50k dense graph/waveform, and 120-slot filmstrip)
                        //    in Detailed and Compact modes.
                        for mode in [PresentationMode::Detailed, PresentationMode::Compact] {
                            for cat in 0..CATEGORIES.len() {
                                let _ = handle.update(app, |view, _, cx| {
                                    view.mode = mode;
                                    view.category = cat;
                                    cx.notify();
                                });
                                let _ = app.update_window(handle.into(), |_, window, app| {
                                    window.draw(app).clear(app);
                                });
                            }
                        }

                        // 2. Verify real dispatched ScrollWheel event adjusts Slider by default.
                        let _ = handle.update(app, |view, _, cx| {
                            view.mode = PresentationMode::Detailed;
                            view.category = 1; // Inputs
                            view.slider_val = 50;
                            cx.notify();
                        });
                        let _ = app.update_window(handle.into(), |_, window, app| {
                            window.draw(app).clear(app);
                        });
                        // Probe vertical points across the Inputs card to hit the slider track
                        // and confirm wheel adjustment updates `slider_val`.
                        let mut slider_moved = false;
                        for y in (120..520).step_by(20) {
                            let _ = app.update_window(handle.into(), |_, window, app| {
                                window.dispatch_event(
                                    PlatformInput::Scroll(ScrollEvent {
                                        position: point(px(260.), px(y as f32)),
                                        delta: ScrollDelta::Lines(point(0., 3.)),
                                        modifiers: Modifiers::none(),
                                        touch_phase: TouchPhase::Moved,
                                        ..Default::default()
                                    }),
                                    app,
                                );
                            });
                            let current = handle.read_with(app, |view, _| view.slider_val).unwrap();
                            if current > 50 {
                                slider_moved = true;
                                break;
                            }
                        }
                        assert!(
                            slider_moved,
                            "Mouse wheel must adjust Slider value by default"
                        );

                        // 3. Verify bidirectional dual-axis scrollbar tracking & retained state
                        //    on Collections (10k virtual table + 2D ScrollHandle canvas).
                        let _ = handle.update(app, |view, _, cx| {
                            view.category = 3; // Collections
                            view.virtual_table_selected = Some(5_000);
                            view.virtual_table_scroll
                                .scroll_to_item(5_000, bd_gui::ui::ScrollStrategy::Center);
                            cx.notify();
                        });
                        let _ = app.update_window(handle.into(), |_, window, app| {
                            window.draw(app).clear(app);
                        });
                        let (max_x, max_y, vp_w, vp_h) = handle
                            .read_with(app, |view, _| {
                                let max = view.dual_scroll.max_offset();
                                let b = view.dual_scroll.bounds();
                                (
                                    f32::from(max.x),
                                    f32::from(max.y),
                                    f32::from(b.size.width),
                                    f32::from(b.size.height),
                                )
                            })
                            .unwrap();
                        assert!(
                            max_x > 100. && max_y > 100.,
                            "2D ScrollHandle must expose non-zero horizontal ({max_x}) and vertical ({max_y}) extents"
                        );
                        let _ = handle.update(app, |view, _, cx| {
                            view.dual_scroll.set_offset(point(px(-180.), px(-220.)));
                            cx.notify();
                        });
                        let _ = app.update_window(handle.into(), |_, window, app| {
                            window.draw(app).clear(app);
                        });
                        let (off_x, off_y) = handle
                            .read_with(app, |view, _| {
                                let o = view.dual_scroll.offset();
                                (-f32::from(o.x), -f32::from(o.y))
                            })
                            .unwrap();
                        let (tx, _) = thumb_geometry(vp_w, max_x, off_x, vp_w).unwrap();
                        let (ty, _) = thumb_geometry(vp_h, max_y, off_y, vp_h).unwrap();
                        assert!(tx > 0. && ty > 0., "Thumbs must advance on both axes");
                        assert_eq!(thumb_geometry(vp_w, 0., off_x, vp_w), None);

                        // Switch category and return: retained selection & scroll stay intact.
                        let _ = handle.update(app, |view, _, cx| {
                            view.category = 5; // Monitoring (50k samples)
                            cx.notify();
                        });
                        let _ = app.update_window(handle.into(), |_, window, app| {
                            window.draw(app).clear(app);
                        });
                        let _ = handle.update(app, |view, _, cx| {
                            view.category = 3; // Back to Collections
                            cx.notify();
                        });
                        let _ = app.update_window(handle.into(), |_, window, app| {
                            window.draw(app).clear(app);
                        });
                        let (retained_sel, retained_off) = handle
                            .read_with(app, |view, _| {
                                (view.virtual_table_selected, view.dual_scroll.offset())
                            })
                            .unwrap();
                        assert_eq!(retained_sel, Some(5_000));
                        assert!((f32::from(retained_off.x) + 180.).abs() < 1.0);
                        assert!((f32::from(retained_off.y) + 220.).abs() < 1.0);
                    });
                    done.set(true);
                    cx.update(|cx| cx.quit());
                }
            })
            .detach();
        });

    if headless {
        assert!(passed.get(), "Components headless check did not complete");
        println!("PASS components catalogue painted all 7 families in Detailed and Compact modes.");
    }
}
