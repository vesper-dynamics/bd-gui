//! Native showcase and headless verification for `bd_gui::motion`.
//!
//! Run interactively with `cargo run --locked --example motion_gallery`.
//! Run headless verification with `cargo run --locked --example motion_gallery -- --headless`.

use bd_gui::{
    AppWindowSpec, ButtonVariant, InteractionState, Role, Shape, Space, SurfaceRole, TextRole,
    apply_state, apply_surface, apply_text, col, color, keyboard_group,
    motion::{
        FeedbackMotion, LEAVE, MORPH, MotionKind, MotionPoint, MotionPolicy, MotionSize,
        SurfaceTransform, apply_transform, request_frame_if_moving,
    },
    palette,
    prelude::*,
    region, row,
    runtime::{RuntimeApp, open_window},
    spacer,
    ui::{App, Bounds, Context, IntoElement, Render, Window, div, point, px, size},
};
use std::{
    cell::Cell,
    rc::Rc,
    time::{Duration, Instant},
};

struct MotionGallery {
    reduced_override: bool,
    immediate_override: bool,
    // 1. Control feedback
    feedback_active: bool,
    feedback: FeedbackMotion,
    // 2. Expansion & contraction
    expanded: bool,
    panel_size: MotionSize,
    // 3. Repositioning
    slot: usize,
    marker_pos: MotionPoint,
    // 4. Reveal / dismissal & continuous surface transformation
    surface_expanded: bool,
    surface: SurfaceTransform,
}

impl MotionGallery {
    fn new() -> Self {
        let now = Instant::now();
        Self {
            reduced_override: false,
            immediate_override: false,
            feedback_active: false,
            feedback: FeedbackMotion::new(0., now),
            expanded: false,
            panel_size: MotionSize::new(size(px(220.), px(56.)), now),
            slot: 0,
            marker_pos: MotionPoint::new(point(px(0.), px(0.)), now),
            surface_expanded: false,
            surface: SurfaceTransform::new(Self::compact_bounds(), true, now),
        }
    }

    fn compact_bounds() -> Bounds<bd_gui::ui::Pixels> {
        Bounds {
            origin: point(px(0.), px(0.)),
            size: size(px(240.), px(64.)),
        }
    }

    fn expanded_bounds() -> Bounds<bd_gui::ui::Pixels> {
        Bounds {
            origin: point(px(0.), px(0.)),
            size: size(px(460.), px(168.)),
        }
    }

    fn policy(&self, cx: &App) -> MotionPolicy {
        MotionPolicy {
            reduced: self.reduced_override || cx.reduce_motion(),
            immediate: self.immediate_override,
        }
    }

    fn toggle_feedback(&mut self, cx: &mut Context<Self>) {
        let now = Instant::now();
        let policy = self.policy(cx);
        self.feedback_active = !self.feedback_active;
        self.feedback
            .set(if self.feedback_active { 1. } else { 0. }, policy, now);
        cx.notify();
    }

    fn toggle_expand(&mut self, cx: &mut Context<Self>) {
        let now = Instant::now();
        let policy = self.policy(cx);
        self.expanded = !self.expanded;
        let target = if self.expanded {
            size(px(360.), px(132.))
        } else {
            size(px(220.), px(56.))
        };
        self.panel_size
            .retarget_with(target, MotionKind::Morph, policy, now);
        cx.notify();
    }

    fn hop_marker(&mut self, slot: usize, cx: &mut Context<Self>) {
        let now = Instant::now();
        let policy = self.policy(cx);
        self.slot = slot;
        let x = px((slot as f32) * 116.);
        self.marker_pos
            .retarget_with(point(x, px(0.)), MotionKind::Reposition, policy, now);
        cx.notify();
    }

    fn toggle_surface_morph(&mut self, now: Instant, policy: MotionPolicy) {
        self.surface_expanded = !self.surface_expanded;
        let target = if self.surface_expanded {
            Self::expanded_bounds()
        } else {
            Self::compact_bounds()
        };
        self.surface
            .morph_to(target, MotionKind::Morph, policy, now);
    }

    fn toggle_surface_reveal(&mut self, now: Instant, policy: MotionPolicy) {
        if self.surface.is_open() {
            self.surface.dismiss(Self::compact_bounds(), policy, now);
        } else {
            let target = if self.surface_expanded {
                Self::expanded_bounds()
            } else {
                Self::compact_bounds()
            };
            self.surface.reveal(target, policy, now);
        }
    }
}

impl Render for MotionGallery {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let now = Instant::now();
        let fb_val = self.feedback.value(now);
        let expand_sz = self.panel_size.value(now);
        let marker = self.marker_pos.value(now);
        let surface_sample = self.surface.sample(now);

        let moving = self.feedback.is_moving(now)
            || self.panel_size.is_moving(now)
            || self.marker_pos.is_moving(now)
            || surface_sample.moving;
        request_frame_if_moving(moving, window);

        let p = palette();
        let policy = self.policy(cx);

        let root = apply_surface(region(), SurfaceRole::Canvas)
            .size_full()
            .p(Space::XL)
            .gap(Space::LG)
            .child(
                row()
                    .gap(Space::SM)
                    .child(apply_text(div(), TextRole::Title).child("Motion Reference"))
                    .child(apply_text(div(), TextRole::Meta).child(if moving {
                        "Animating"
                    } else {
                        "Settled (idle)"
                    }))
                    .child(spacer())
                    .child(
                        apply_state(
                            div(),
                            ButtonVariant::Secondary,
                            if self.reduced_override {
                                InteractionState::selected()
                            } else {
                                InteractionState::resting()
                            },
                        )
                        .id("toggle-reduced")
                        .px(Space::MD)
                        .py(Space::XS)
                        .rounded(Shape::md())
                        .on_click(cx.listener(|this, _, _, cx| {
                            this.reduced_override = !this.reduced_override;
                            cx.notify();
                        }))
                        .child("Reduced motion"),
                    )
                    .child(
                        apply_state(
                            div(),
                            ButtonVariant::Secondary,
                            if self.immediate_override {
                                InteractionState::selected()
                            } else {
                                InteractionState::resting()
                            },
                        )
                        .id("toggle-immediate")
                        .px(Space::MD)
                        .py(Space::XS)
                        .rounded(Shape::md())
                        .on_click(cx.listener(|this, _, _, cx| {
                            this.immediate_override = !this.immediate_override;
                            cx.notify();
                        }))
                        .child("Keyboard immediate"),
                    ),
            )
            .child(
                div()
                    .flex()
                    .flex_wrap()
                    .gap(Space::LG)
                    .child(
                        apply_surface(col().gap(Space::SM), SurfaceRole::Content)
                            .w(px(360.))
                            .p(Space::LG)
                            .rounded(Shape::lg())
                            .child(apply_text(div(), TextRole::Heading).child("Control Feedback"))
                            .child(
                                apply_state(
                                    div(),
                                    ButtonVariant::Primary,
                                    if self.feedback_active {
                                        InteractionState::selected()
                                    } else {
                                        InteractionState::resting()
                                    },
                                )
                                .id("feedback-btn")
                                .px(Space::MD)
                                .py(Space::XS)
                                .rounded(Shape::md())
                                .on_click(cx.listener(|this, _, _, cx| this.toggle_feedback(cx)))
                                .child(format!("Emphasis {:.0}%", fb_val * 100.)),
                            )
                            .child(
                                div()
                                    .w_full()
                                    .h(px(8.))
                                    .rounded(Shape::full())
                                    .bg(p.raised)
                                    .overflow_hidden()
                                    .child(
                                        div()
                                            .h_full()
                                            .w(px(312. * fb_val))
                                            .rounded(Shape::full())
                                            .bg(color(Role::Accent)),
                                    ),
                            ),
                    )
                    .child(
                        apply_surface(col().gap(Space::SM), SurfaceRole::Content)
                            .w(px(392.))
                            .p(Space::LG)
                            .rounded(Shape::lg())
                            .child(apply_text(div(), TextRole::Heading).child("Repositioning"))
                            .child(row().gap(Space::XS).children((0..3).map(|idx| {
                                apply_state(
                                    div(),
                                    ButtonVariant::Ghost,
                                    if self.slot == idx {
                                        InteractionState::selected()
                                    } else {
                                        InteractionState::resting()
                                    },
                                )
                                .id(("slot", idx))
                                .w(px(108.))
                                .py(Space::XS)
                                .rounded(Shape::md())
                                .flex()
                                .justify_center()
                                .on_click(
                                    cx.listener(move |this, _, _, cx| this.hop_marker(idx, cx)),
                                )
                                .child(format!("Slot {}", idx + 1))
                            })))
                            .child(
                                div()
                                    .relative()
                                    .w(px(340.))
                                    .h(px(6.))
                                    .rounded(Shape::full())
                                    .bg(p.raised)
                                    .child(
                                        div()
                                            .absolute()
                                            .top_0()
                                            .left(marker.x)
                                            .w(px(108.))
                                            .h_full()
                                            .rounded(Shape::full())
                                            .bg(color(Role::Accent)),
                                    ),
                            ),
                    ),
            )
            .child(
                div()
                    .flex()
                    .flex_wrap()
                    .gap(Space::LG)
                    .child(
                        apply_surface(col().gap(Space::SM), SurfaceRole::Content)
                            .p(Space::LG)
                            .rounded(Shape::lg())
                            .child(
                                row()
                                    .gap(Space::SM)
                                    .child(
                                        apply_text(div(), TextRole::Heading)
                                            .child("Expansion & Contraction"),
                                    )
                                    .child(
                                        apply_state(
                                            div(),
                                            ButtonVariant::Secondary,
                                            InteractionState::resting(),
                                        )
                                        .id("toggle-expand")
                                        .px(Space::SM)
                                        .py(Space::XXS)
                                        .rounded(Shape::sm())
                                        .on_click(
                                            cx.listener(|this, _, _, cx| this.toggle_expand(cx)),
                                        )
                                        .child(if self.expanded { "Contract" } else { "Expand" }),
                                    ),
                            )
                            .child(
                                apply_surface(div(), SurfaceRole::Raised)
                                    .w(expand_sz.width)
                                    .h(expand_sz.height)
                                    .p(Space::MD)
                                    .rounded(Shape::md())
                                    .overflow_hidden()
                                    .child(apply_text(div(), TextRole::Meta).child(format!(
                                        "{:.0} × {:.0} px · interruptible",
                                        f32::from(expand_sz.width),
                                        f32::from(expand_sz.height)
                                    ))),
                            ),
                    )
                    .child(
                        apply_surface(col().gap(Space::SM), SurfaceRole::Content)
                            .p(Space::LG)
                            .rounded(Shape::lg())
                            .child(
                                row()
                                    .gap(Space::SM)
                                    .child(
                                        apply_text(div(), TextRole::Heading)
                                            .child("Continuous Surface Transform"),
                                    )
                                    .child(
                                        apply_state(
                                            div(),
                                            ButtonVariant::Primary,
                                            InteractionState::resting(),
                                        )
                                        .id("morph-surface")
                                        .px(Space::SM)
                                        .py(Space::XXS)
                                        .rounded(Shape::sm())
                                        .on_click(cx.listener(move |this, _, _, cx| {
                                            this.toggle_surface_morph(Instant::now(), policy);
                                            cx.notify();
                                        }))
                                        .child(
                                            if self.surface_expanded {
                                                "Reverse to compact"
                                            } else {
                                                "Morph to expanded"
                                            },
                                        ),
                                    )
                                    .child(
                                        apply_state(
                                            div(),
                                            ButtonVariant::Secondary,
                                            InteractionState::resting(),
                                        )
                                        .id("reveal-surface")
                                        .px(Space::SM)
                                        .py(Space::XXS)
                                        .rounded(Shape::sm())
                                        .on_click(cx.listener(move |this, _, _, cx| {
                                            this.toggle_surface_reveal(Instant::now(), policy);
                                            cx.notify();
                                        }))
                                        .child(
                                            if self.surface.is_open() {
                                                "Dismiss"
                                            } else {
                                                "Reveal"
                                            },
                                        ),
                                    ),
                            )
                            .when(surface_sample.visible, |box_div| {
                                box_div.child(
                                    apply_transform(
                                        apply_surface(div(), SurfaceRole::Overlay)
                                            .p(Space::MD)
                                            .rounded(Shape::lg()),
                                        surface_sample,
                                    )
                                    .child(
                                        apply_text(div(), TextRole::Label).child(format!(
                                            "{:.0} × {:.0} px · opacity {:.0}% · {}",
                                            f32::from(surface_sample.bounds.size.width),
                                            f32::from(surface_sample.bounds.size.height),
                                            surface_sample.opacity * 100.,
                                            if surface_sample.interactive {
                                                "interactive"
                                            } else {
                                                "pass-through"
                                            }
                                        )),
                                    ),
                                )
                            }),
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
            let spec = AppWindowSpec::standard("org.babydragon.motion")
                .expect("valid motion gallery ID")
                .with_title("Baby Dragon · Motion Reference");
            let opening = open_window(cx, &spec, |_, _| MotionGallery::new());
            cx.spawn(async move |cx| {
                let handle = opening.await.expect("open motion gallery window");
                cx.update(|cx| cx.activate(true));
                if headless {
                    cx.update(|app| {
                        // 1. Paint settled initial frame.
                        let _ = app.update_window(handle.into(), |_, window, app| {
                            window.draw(app).clear(app);
                        });
                        // 2. Drive continuous surface transform, interrupt & reverse midway.
                        let _ = handle.update(app, |view, _, _| {
                            let t0 = Instant::now();
                            view.toggle_surface_morph(t0, MotionPolicy::standard());
                            let mid = t0 + Duration::from_millis(120);
                            let mid_sample = view.surface.sample(mid);
                            assert!(mid_sample.moving);
                            assert!(
                                mid_sample.bounds.size.width
                                    > MotionGallery::compact_bounds().size.width
                                    && mid_sample.bounds.size.width
                                        < MotionGallery::expanded_bounds().size.width
                            );
                            // Interrupt and reverse from the displayed geometry.
                            view.toggle_surface_morph(mid, MotionPolicy::standard());
                            assert_eq!(view.surface.sample(mid).bounds, mid_sample.bounds);
                            let settled = view.surface.sample(mid + MORPH);
                            assert!(!settled.moving);
                            assert_eq!(settled.bounds, MotionGallery::compact_bounds());

                            // 3. Dismiss disables interactivity immediately and settles hidden.
                            view.toggle_surface_reveal(mid + MORPH, MotionPolicy::standard());
                            assert!(
                                !view
                                    .surface
                                    .sample(mid + MORPH + Duration::from_millis(10))
                                    .interactive
                            );
                            let gone = view.surface.sample(mid + MORPH + LEAVE);
                            assert!(!gone.moving && !gone.visible && !gone.interactive);

                            // 4. Keyboard-immediate & reduced-motion policies settle in one step.
                            view.toggle_surface_reveal(
                                mid + MORPH + LEAVE,
                                MotionPolicy::immediate(),
                            );
                            let snap = view.surface.sample(mid + MORPH + LEAVE);
                            assert!(!snap.moving && snap.visible && snap.interactive);
                        });
                        // 5. Paint updated frame.
                        let _ = app.update_window(handle.into(), |_, window, app| {
                            window.draw(app).clear(app);
                        });
                    });
                    done.set(true);
                    cx.update(|cx| cx.quit());
                }
            })
            .detach();
        });

    if headless {
        assert!(passed.get(), "Motion headless check did not complete");
        println!(
            "PASS motion reference verified mid-flight reversal, settle-to-idle, dismiss gating, and immediate policy."
        );
    }
}
