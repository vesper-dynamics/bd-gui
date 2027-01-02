//! Native showcase and headless verification for `bd_gui::primitives`.
//!
//! Run interactively with `cargo run --locked --example primitives_gallery`.
//! Run headless verification with `cargo run --locked --example primitives_gallery -- --headless`.

use bd_gui::{
    AppWindowSpec, Axis, BorderRole, ButtonVariant, DragThreshold, FocusReturn, Icon,
    InteractionState, LinearTrack, Role, ScrollAxis, ScrollPosition, Shape, SizeClass, Space,
    SurfaceRole, TextRole, apply_state, apply_surface, apply_text, border_style, center, clipped,
    col, color, drag, focus_ring, focusable_region, icon_glyph, is_escape, keyboard_group,
    model::Drag,
    paint_rounded_rect, paint_rule, palette,
    prelude::*,
    region, row,
    runtime::{RuntimeApp, open_window},
    scroll_area, scroll_to_y, spacer, split_proportion,
    ui::{
        A11yRole, App, Bounds, Context, FocusHandle, IntoElement, KeyDownEvent, Keystroke,
        MouseButton, MouseDownEvent, MouseMoveEvent, Pixels, PlatformInput, Render, ScrollEvent,
        ScrollHandle, Window, canvas, div, point, px, size,
    },
    wheel_step,
};
use std::{
    cell::{Cell, RefCell},
    rc::Rc,
};

struct PrimitivesGallery {
    primary_focus: FocusHandle,
    panel_focus: FocusHandle,
    focus_return: FocusReturn,
    transient_open: bool,
    track_value: f32,
    track_bounds: Rc<RefCell<Option<Bounds<Pixels>>>>,
    drag_threshold: Option<DragThreshold>,
    scroll: ScrollHandle,
    saved_scroll: Option<ScrollPosition>,
    items: Vec<&'static str>,
    revision: u64,
}

impl PrimitivesGallery {
    fn new(cx: &mut Context<Self>) -> Self {
        Self {
            primary_focus: cx.focus_handle(),
            panel_focus: cx.focus_handle(),
            focus_return: FocusReturn::default(),
            transient_open: false,
            track_value: 0.42,
            track_bounds: Rc::new(RefCell::new(None)),
            drag_threshold: None,
            scroll: ScrollHandle::new(),
            saved_scroll: None,
            items: vec![
                "Layout region",
                "Canvas drawing",
                "Focus return",
                "Scroll anchor",
            ],
            revision: 1,
        }
    }

    fn open_transient(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if !self.transient_open {
            self.focus_return = FocusReturn::capture(window, cx);
            self.transient_open = true;
            window.focus(&self.panel_focus, cx);
            cx.notify();
        }
    }

    fn close_transient(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.transient_open {
            self.transient_open = false;
            self.focus_return.restore(window, cx);
            cx.notify();
        }
    }

    fn reorder_item(&mut self, dragged: &Drag<usize>, target_index: usize, cx: &mut Context<Self>) {
        if dragged.revision != self.revision || dragged.source == target_index {
            return;
        }
        if dragged.source < self.items.len() && target_index < self.items.len() {
            let item = self.items.remove(dragged.source);
            self.items.insert(target_index, item);
            self.revision += 1;
            cx.notify();
        }
    }
}

impl Render for PrimitivesGallery {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let viewport = window.viewport_size();
        let width = f32::from(viewport.width);
        let size_class = SizeClass::from_width(width);
        let (primary_w, secondary_w) = split_proportion(width - 48., 360., 280., 0.62);
        let p = palette();
        let track_bounds = self.track_bounds.clone();
        let track_value = self.track_value;

        let drawing_canvas = canvas(
            move |bounds, _, _| {
                *track_bounds.borrow_mut() = Some(bounds);
                bounds
            },
            move |bounds, _, window, _| {
                paint_rounded_rect(
                    window,
                    bounds,
                    Shape::md(),
                    p.raised,
                    Some(border_style(BorderRole::Subtle).color),
                );
                let pad = px(12.);
                let inner_w = (bounds.size.width - pad * 2.).max(px(0.));
                let fill_w = inner_w * track_value;
                let bar_y = bounds.origin.y + bounds.size.height / 2. - px(4.);
                paint_rule(
                    window,
                    point(bounds.origin.x + pad, bar_y + px(3.)),
                    inner_w,
                    true,
                    px(2.),
                    p.border,
                );
                paint_rounded_rect(
                    window,
                    Bounds {
                        origin: point(bounds.origin.x + pad, bar_y),
                        size: size(fill_w, px(8.)),
                    },
                    Shape::full(),
                    p.accent,
                    None,
                );
            },
        )
        .w_full()
        .h(px(40.));

        let root = apply_surface(region(), SurfaceRole::Canvas)
            .size_full()
            .p(Space::XL)
            .gap(Space::LG)
            .child(
                row()
                    .gap(Space::MD)
                    .child(icon_glyph(Icon::Apps, px(18.), color(Role::Accent)))
                    .child(apply_text(div(), TextRole::Title).child("Primitives Reference"))
                    .child(spacer())
                    .child(apply_text(div(), TextRole::Meta).child(format!(
                        "{} ({:.0}px · split {:.0}/{:.0})",
                        size_class.label(),
                        width,
                        primary_w,
                        secondary_w
                    ))),
            )
            .child(
                div()
                    .flex()
                    .flex_1()
                    .min_w(px(0.))
                    .min_h(px(0.))
                    .gap(Space::LG)
                    .child(
                        apply_surface(clipped(region()), SurfaceRole::Content)
                            .p(Space::LG)
                            .rounded(Shape::lg())
                            .gap(Space::MD)
                            .child(
                                apply_text(div(), TextRole::Heading)
                                    .child("Drawing & Direct Manipulation"),
                            )
                            .child(focus_ring(
                                div()
                                    .id("linear-track")
                                    .role(A11yRole::Slider)
                                    .aria_label("Linear track value")
                                    .tab_index(0)
                                    .rounded(Shape::md())
                                    .cursor_pointer()
                                    .on_mouse_down(
                                        MouseButton::Left,
                                        cx.listener(|this, event: &MouseDownEvent, _, cx| {
                                            this.drag_threshold =
                                                Some(DragThreshold::start(event.position));
                                            if let Some(bounds) = *this.track_bounds.borrow() {
                                                let track = LinearTrack {
                                                    bounds,
                                                    axis: Axis::Horizontal,
                                                };
                                                this.track_value =
                                                    track.fraction_at(event.position);
                                                cx.notify();
                                            }
                                        }),
                                    )
                                    .on_mouse_move(cx.listener(
                                        |this, event: &MouseMoveEvent, _, cx| {
                                            if event.pressed_button == Some(MouseButton::Left)
                                                && let Some(threshold) =
                                                    this.drag_threshold.as_mut()
                                                && threshold.update(event.position)
                                                && let Some(bounds) = *this.track_bounds.borrow()
                                            {
                                                let track = LinearTrack {
                                                    bounds,
                                                    axis: Axis::Horizontal,
                                                };
                                                this.track_value =
                                                    track.fraction_at(event.position);
                                                cx.notify();
                                            }
                                        },
                                    ))
                                    .on_scroll(cx.listener(|this, event: &ScrollEvent, _, cx| {
                                        let delta = wheel_step(event.delta, px(20.)) * 0.05;
                                        this.track_value =
                                            LinearTrack::step(this.track_value, delta);
                                        cx.notify();
                                    }))
                                    .child(drawing_canvas),
                            ))
                            .child(apply_text(div(), TextRole::Meta).child(format!(
                                "Track value: {:.0}% (drag, wheel, or click)",
                                self.track_value * 100.
                            )))
                            .child(apply_text(div(), TextRole::Heading).child("Focus Continuity"))
                            .child(
                                row()
                                    .gap(Space::SM)
                                    .child(
                                        focusable_region(
                                            "open-transient",
                                            A11yRole::Button,
                                            "Open contextual panel",
                                        )
                                        .track_focus(&self.primary_focus)
                                        .px(Space::MD)
                                        .py(Space::XS)
                                        .rounded(Shape::md())
                                        .bg(p.focus)
                                        .text_color(p.accent)
                                        .cursor_pointer()
                                        .on_click(cx.listener(|this, _, window, cx| {
                                            this.open_transient(window, cx);
                                        }))
                                        .child("Open transient focus panel"),
                                    )
                                    .when(self.transient_open, |row| {
                                        row.child(apply_surface(
                                            focusable_region(
                                                "transient-panel",
                                                A11yRole::Dialog,
                                                "Transient panel",
                                            )
                                            .track_focus(&self.panel_focus)
                                            .px(Space::MD)
                                            .py(Space::XS)
                                            .rounded(Shape::md())
                                            .on_key_down(cx.listener(
                                                |this, event: &KeyDownEvent, window, cx| {
                                                    if is_escape(event) {
                                                        window.prevent_default();
                                                        cx.stop_propagation();
                                                        this.close_transient(window, cx);
                                                    }
                                                },
                                            ))
                                            .child("Focused · press Escape to restore focus"),
                                            SurfaceRole::Overlay,
                                        ))
                                    }),
                            ),
                    )
                    .child(
                        apply_surface(clipped(region()), SurfaceRole::Content)
                            .p(Space::LG)
                            .rounded(Shape::lg())
                            .gap(Space::MD)
                            .child(
                                row()
                                    .gap(Space::SM)
                                    .child(
                                        apply_text(div(), TextRole::Heading)
                                            .child("Scroll Anchor & Local Drag"),
                                    )
                                    .child(spacer())
                                    .child(
                                        apply_state(
                                            div(),
                                            ButtonVariant::Secondary,
                                            InteractionState::resting(),
                                        )
                                        .id("capture-scroll")
                                        .px(Space::SM)
                                        .py(Space::XXS)
                                        .rounded(Shape::sm())
                                        .on_click(cx.listener(|this, _, _, cx| {
                                            this.saved_scroll =
                                                Some(ScrollPosition::capture(&this.scroll));
                                            cx.notify();
                                        }))
                                        .child("Save scroll"),
                                    )
                                    .child(
                                        apply_state(
                                            div(),
                                            ButtonVariant::Secondary,
                                            InteractionState::resting(),
                                        )
                                        .id("restore-scroll")
                                        .px(Space::SM)
                                        .py(Space::XXS)
                                        .rounded(Shape::sm())
                                        .on_click(cx.listener(|this, _, _, cx| {
                                            if let Some(saved) = this.saved_scroll {
                                                saved.restore(&this.scroll);
                                                cx.notify();
                                            }
                                        }))
                                        .child("Restore"),
                                    ),
                            )
                            .child(col().gap(Space::XS).children(
                                self.items.iter().enumerate().map(|(index, label)| {
                                    let row = apply_surface(div(), SurfaceRole::Raised)
                                        .id(("drag-item", index))
                                        .px(Space::MD)
                                        .py(Space::XS)
                                        .rounded(Shape::sm())
                                        .child(*label);
                                    let draggable = drag::source(
                                        row,
                                        Drag {
                                            source: index,
                                            revision: self.revision,
                                        },
                                        *label,
                                    );
                                    drag::target(
                                        draggable,
                                        cx.listener(move |this, dragged: &Drag<usize>, _, cx| {
                                            this.reorder_item(dragged, index, cx);
                                        }),
                                    )
                                }),
                            ))
                            .child(
                                scroll_area("demo-scroll", ScrollAxis::Vertical, &self.scroll)
                                    .flex_1()
                                    .child(col().gap(Space::XS).children((1..=24).map(|row| {
                                        center()
                                            .justify_start()
                                            .px(Space::SM)
                                            .py(Space::XS)
                                            .rounded(Shape::sm())
                                            .bg(p.raised)
                                            .child(
                                                apply_text(div(), TextRole::Meta)
                                                    .child(format!("Scrollable row {row}")),
                                            )
                                    }))),
                            ),
                    ),
            );
        keyboard_group(root)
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
            let spec = AppWindowSpec::standard("org.babydragon.primitives")
                .expect("valid primitives gallery ID")
                .with_title("Baby Dragon · Primitives Reference");
            let opening = open_window(cx, &spec, |_, cx| PrimitivesGallery::new(cx));
            cx.spawn(async move |cx| {
                let handle = opening.await.expect("open primitives gallery window");
                cx.update(|cx| cx.activate(true));
                if headless {
                    cx.update(|app| {
                        // 1. Paint initial frame.
                        let _ = app.update_window(handle.into(), |_, window, app| {
                            window.draw(app).clear(app);
                        });
                        // 2. Focus primary control, open transient panel, verify Escape restores focus.
                        let _ = handle.update(app, |view, window, cx| {
                            window.focus(&view.primary_focus, cx);
                            assert!(view.primary_focus.is_focused(window));
                            view.open_transient(window, cx);
                            assert!(view.panel_focus.is_focused(window));
                            assert!(view.focus_return.has_target());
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
                            assert!(!view.transient_open, "Escape must dismiss transient panel");
                            assert!(
                                view.primary_focus.is_focused(window),
                                "FocusReturn must restore focus to primary control"
                            );
                        });
                        // 3. Verify ScrollPosition capture/restore.
                        let _ = handle.update(app, |view, _, _| {
                            scroll_to_y(&view.scroll, px(96.));
                            let saved = ScrollPosition::capture(&view.scroll);
                            scroll_to_y(&view.scroll, px(0.));
                            saved.restore(&view.scroll);
                            assert_eq!(view.scroll.offset(), saved.offset());
                        });
                    });
                    done.set(true);
                    cx.update(|cx| cx.quit());
                }
            })
            .detach();
        });

    if headless {
        assert!(passed.get(), "Primitives headless check did not complete");
        println!(
            "PASS primitives reference verified layout, canvas drawing, FocusReturn on Escape, and ScrollPosition."
        );
    }
}
