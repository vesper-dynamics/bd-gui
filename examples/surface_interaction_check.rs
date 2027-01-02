//! Private GPUI interaction fixture for attached popovers, menus, dialogs over live
//! work, resizable workspaces, and headers under pressure.
use bd_gui::{
    AnchorBounds, AnchoredPopover, AppHeader, AppWindowSpec, HeaderMenuIntent, HeaderMenuState,
    Icon, IconAssets, MenuEntry, MenuItem, PopoverPlacement, PopupMenu, PresentationMode,
    SplitAxis, SplitWorkspace, TabItem, WorkspaceContent, WorkspaceIntent, attached_header_menu,
    header_menu_dropdown, icon_button, interaction::ModalScope, keyboard_group, tab_strip,
};
use gpui::{
    App, AppContext, Bounds, Context, FocusHandle, KeyDownEvent, Keystroke, MouseButton,
    MouseDownEvent, MouseMoveEvent, MouseUpEvent, Pixels, PlatformInput, Point, Window, div, point,
    prelude::*, px,
};
use std::{
    cell::Cell,
    rc::Rc,
    time::{Duration, Instant},
};

struct Fixture {
    focus: FocusHandle,
    dialog_focus: FocusHandle,
    header_menu: HeaderMenuState,
    popover: AnchoredPopover,
    menu: PopupMenu,
    modal: ModalScope,
    workspace: SplitWorkspace,
    intent: WorkspaceIntent,
    tab: usize,
    chosen: Option<usize>,
    work_clicks: usize,
    outer_keys: usize,
    card_clicks: usize,
    // Painted geometry
    trigger: AnchorBounds,
    card: AnchorBounds,
    work: AnchorBounds,
    action: AnchorBounds,
    dropdown: AnchorBounds,
    lower: AnchorBounds,
}

impl Fixture {
    fn new(cx: &mut Context<Self>) -> Self {
        Self {
            focus: cx.focus_handle(),
            dialog_focus: cx.focus_handle().tab_stop(true),
            header_menu: HeaderMenuState::default(),
            popover: AnchoredPopover::new(PopoverPlacement::BelowEnd, 200., cx),
            menu: PopupMenu::new(PopoverPlacement::BelowStart, 200., cx),
            modal: ModalScope::new(cx),
            workspace: SplitWorkspace::new(240., 240., 300.).with_split_axis(SplitAxis::Vertical),
            intent: WorkspaceIntent {
                leading_open: true,
                ..WorkspaceIntent::default()
            },
            tab: 0,
            chosen: None,
            work_clicks: 0,
            outer_keys: 0,
            card_clicks: 0,
            trigger: AnchorBounds::default(),
            card: AnchorBounds::default(),
            work: AnchorBounds::default(),
            action: AnchorBounds::default(),
            dropdown: AnchorBounds::default(),
            lower: AnchorBounds::default(),
        }
    }
}

impl gpui::Render for Fixture {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let weak = cx.weak_entity();
        let update = move |f: fn(&mut Self, &mut Window, &mut Context<Self>)| {
            let weak = weak.clone();
            move |window: &mut Window, cx: &mut App| {
                let _ = weak.update(cx, |v, cx| {
                    f(v, window, cx);
                    cx.notify();
                });
            }
        };
        let tabs: Vec<_> = (0..40)
            .map(|i| TabItem {
                label: format!("A long document name {i}").into(),
                icon: None,
            })
            .collect();
        let weak = cx.weak_entity();
        let strip = tab_strip(
            "tabs",
            &tabs,
            self.tab,
            PresentationMode::Compact,
            move |index, _, cx| {
                let _ = weak.update(cx, |v, cx| {
                    v.tab = index;
                    cx.notify();
                });
            },
        );
        let dropdown = self.header_menu.active_group.map(|_| {
            self.dropdown
                .track(header_menu_dropdown().w(px(180.)).h(px(80.)))
        });
        let bell = icon_button("bell", Icon::Bell, "Activity", self.popover.is_open()).on_click(
            cx.listener(|v, _, window, cx| {
                v.popover.toggle(window, cx);
                cx.notify();
            }),
        );
        let header = AppHeader::new()
            .left(attached_header_menu(
                "menu",
                px(100.),
                &self.header_menu,
                &["File", "Edit"],
                div(),
                dropdown,
                cx.listener(|v, intent: &HeaderMenuIntent, _, cx| {
                    v.header_menu.apply(*intent);
                    cx.notify();
                }),
            ))
            .middle(strip)
            .right(self.trigger.track(self.popover.trigger(bell)))
            .render(window, |_, _, _| {});

        let work = self.work.track(
            div()
                .id("work")
                .size(px(160.))
                .on_click(cx.listener(|v, _, _, cx| {
                    v.work_clicks += 1;
                    cx.notify();
                }))
                .on_mouse_down(
                    MouseButton::Right,
                    cx.listener(|v, event: &MouseDownEvent, window, cx| {
                        v.menu.open_at_pointer(event.position, window, cx);
                        cx.notify();
                    }),
                ),
        );
        let weak = cx.weak_entity();
        let body = self.workspace.render(
            window,
            self.intent,
            bd_gui::motion::MotionPolicy::immediate(),
            WorkspaceContent::new(work)
                .leading(div(), div())
                .secondary(self.lower.track(div().size_full())),
            move |resize, _, cx| {
                let _ = weak.update(cx, |v, cx| {
                    v.workspace
                        .apply_resize(resize, &mut v.intent, Instant::now());
                    cx.notify();
                });
            },
        );

        let popover = self.popover.render(
            window,
            self.card.track(
                div()
                    .id("card")
                    .w_full()
                    .h(px(90.))
                    .on_click(cx.listener(|v, _, _, _| v.card_clicks += 1)),
            ),
            update(|v, window, cx| v.popover.close(window, cx)),
        );
        let entries: [MenuEntry; 4] = [
            MenuItem::new("Open").into(),
            MenuItem::new("Paste").disabled(true).into(),
            MenuEntry::Separator,
            MenuItem::new("Delete").destructive().into(),
        ];
        let weak = cx.weak_entity();
        let menu = self.menu.render(
            window,
            &entries,
            move |index, window, cx| {
                let _ = weak.update(cx, |v, cx| {
                    v.chosen = Some(index);
                    v.menu.close(window, cx);
                    cx.notify();
                });
            },
            update(|v, window, cx| v.menu.close(window, cx)),
        );
        let content = div()
            .size_full()
            .flex()
            .flex_col()
            .child(header)
            .child(div().flex_1().min_h(px(0.)).child(body))
            .children(popover)
            .children(menu);

        let root = keyboard_group(div())
            .size_full()
            .track_focus(&self.focus)
            .on_key_down(cx.listener(|v, _, _, _| v.outer_keys += 1));
        if !self.modal.is_open() {
            return root.child(content);
        }
        let action = self.action.track(
            div()
                .id("confirm")
                .track_focus(&self.dialog_focus)
                .size(px(40.)),
        );
        root.child(
            self.modal
                .over(content, "Delete?", 300., action, move |_, window, cx| {
                    update(|v, window, cx| v.modal.close(window, cx))(window, cx)
                }),
        )
    }
}

fn pointer(w: &mut Window, app: &mut App, position: Point<Pixels>, held: bool) {
    w.dispatch_event(
        PlatformInput::MouseMove(MouseMoveEvent {
            position,
            pressed_button: held.then_some(MouseButton::Left),
            ..Default::default()
        }),
        app,
    );
    w.draw(app).clear(app);
}
fn press(w: &mut Window, app: &mut App, position: Point<Pixels>, button: MouseButton) {
    pointer(w, app, position, false);
    w.dispatch_event(
        PlatformInput::MouseDown(MouseDownEvent {
            position,
            button,
            click_count: 1,
            ..Default::default()
        }),
        app,
    );
    w.draw(app).clear(app);
}
fn release(w: &mut Window, app: &mut App, position: Point<Pixels>, button: MouseButton) {
    w.dispatch_event(
        PlatformInput::MouseUp(MouseUpEvent {
            position,
            button,
            click_count: 1,
            ..Default::default()
        }),
        app,
    );
    w.draw(app).clear(app);
}
fn click(w: &mut Window, app: &mut App, position: Point<Pixels>) {
    press(w, app, position, MouseButton::Left);
    release(w, app, position, MouseButton::Left);
}
fn key(w: &mut Window, app: &mut App, name: &'static str) {
    w.dispatch_event(
        PlatformInput::KeyDown(KeyDownEvent {
            keystroke: Keystroke::parse(name).unwrap(),
            is_held: false,
            prefer_character_input: false,
        }),
        app,
    );
    w.draw(app).clear(app);
}
/// Let reveals become visible, then let measured geometry position the next frame.
fn settle(w: &mut Window, app: &mut App) {
    for _ in 0..2 {
        std::thread::sleep(Duration::from_millis(60));
        w.refresh();
        w.draw(app).clear(app);
    }
}
fn redraw(w: &mut Window, app: &mut App) {
    for _ in 0..2 {
        w.refresh();
        w.draw(app).clear(app);
    }
}
fn inside(outer: Bounds<Pixels>, inner: Bounds<Pixels>) -> bool {
    outer.contains(&inner.origin) && outer.contains(&(inner.bottom_right() - point(px(1.), px(1.))))
}

fn run(w: &mut Window, app: &mut App, root: gpui::Entity<Fixture>) {
    app.set_reduce_motion(true);
    let focus = root.read(app).focus.clone();
    w.focus(&focus, app);
    settle(w, app);
    let screen = Bounds {
        origin: Point::default(),
        size: w.viewport_size(),
    };

    // Forty long tabs never push the trailing action out of the window.
    let trigger = root.read(app).trigger.get().unwrap();
    assert!(inside(screen, trigger), "trailing action was pushed out");

    // The popover hangs from its trigger, sharing its trailing edge.
    click(w, app, trigger.center());
    settle(w, app);
    assert!(root.read(app).popover.is_open());
    let card = root.read(app).card.get().unwrap();
    assert!(inside(screen, card));
    assert!(card.top() > trigger.bottom() && card.top() < trigger.bottom() + px(40.));
    assert!(card.right() <= trigger.right() && card.right() > trigger.left() - px(20.));
    // Its trigger closes it instead of closing and reopening it.
    click(w, app, trigger.center());
    assert!(!root.read(app).popover.is_open());
    // Escape closes it and returns focus to the control that had it.
    w.focus(&focus, app);
    root.update(app, |v, cx| v.popover.open(w, cx));
    settle(w, app);
    assert!(!focus.is_focused(w), "popover did not take the keyboard");
    key(w, app, "escape");
    assert!(!root.read(app).popover.is_open() && focus.is_focused(w));
    // An outside click dismisses and still reaches its target.
    click(w, app, trigger.center());
    let work = root.read(app).work.get().unwrap();
    click(w, app, work.center());
    assert!(!root.read(app).popover.is_open());
    assert_eq!(root.read(app).work_clicks, 1, "outside click was swallowed");

    // Context menu: opens at the pointer, skips unavailable entries, selects by key.
    w.focus(&focus, app);
    press(w, app, work.center(), MouseButton::Right);
    release(w, app, work.center(), MouseButton::Right);
    settle(w, app);
    assert!(root.read(app).menu.is_open());
    key(w, app, "down");
    key(w, app, "down");
    key(w, app, "enter");
    assert_eq!(root.read(app).chosen, Some(3));
    assert!(!root.read(app).menu.is_open() && focus.is_focused(w));
    press(w, app, work.center(), MouseButton::Right);
    release(w, app, work.center(), MouseButton::Right);
    settle(w, app);
    click(w, app, work.center() + point(px(30.), px(18.)));
    assert_eq!(root.read(app).chosen, Some(0), "pointer selection failed");

    // Header dropdown opens under its own group and lets outside clicks through.
    root.update(app, |v, _| {
        v.header_menu.apply(HeaderMenuIntent::Toggle);
        v.header_menu.apply(HeaderMenuIntent::ToggleGroup(0));
    });
    settle(w, app);
    let first = root.read(app).dropdown.get().unwrap();
    root.update(app, |v, _| {
        v.header_menu.apply(HeaderMenuIntent::ToggleGroup(1));
    });
    settle(w, app);
    let second = root.read(app).dropdown.get().unwrap();
    assert!(second.left() > first.left() && second.top() == first.top());
    let before = root.read(app).work_clicks;
    click(w, app, work.center());
    assert!(!root.read(app).header_menu.is_expanded());
    assert_eq!(root.read(app).work_clicks, before + 1);

    // A dialog keeps the work in place, blocks it, and keeps the keyboard.
    w.focus(&focus, app);
    root.update(app, |v, cx| v.modal.open(w, cx));
    settle(w, app);
    assert_eq!(
        root.read(app).work.get(),
        Some(work),
        "work moved or vanished"
    );
    let before = root.read(app).work_clicks;
    click(w, app, work.center());
    assert_eq!(root.read(app).work_clicks, before, "work took a click");
    let dialog = root.read(app).dialog_focus.clone();
    root.update(app, |v, _| v.outer_keys = 0);
    for name in ["tab", "tab", "shift-tab"] {
        key(w, app, name);
        assert!(dialog.is_focused(w), "{name} left the dialog");
    }
    key(w, app, "ctrl-s");
    assert_eq!(root.read(app).outer_keys, 0, "shortcut reached the work");
    key(w, app, "escape");
    assert!(!root.read(app).modal.is_open() && focus.is_focused(w));

    // The sidebar edge follows the pointer past its own thin bounds.
    settle(w, app);
    let edge = root.read(app).work.get().unwrap().left();
    let grab = point(edge - px(3.), px(300.));
    press(w, app, grab, MouseButton::Left);
    pointer(w, app, grab + point(px(70.), px(0.)), true);
    settle(w, app);
    let moved = root.read(app).work.get().unwrap().left();
    assert_eq!(moved - edge, px(70.), "edge did not follow the pointer");
    release(w, app, grab + point(px(70.), px(0.)), MouseButton::Left);
    pointer(w, app, grab, false);
    settle(w, app);
    assert_eq!(root.read(app).work.get().unwrap().left(), moved);

    // Arrow keys move the same edge once Tab reaches it.
    w.focus(&focus, app);
    for _ in 0..80 {
        key(w, app, "tab");
        key(w, app, "right");
        redraw(w, app);
        if root.read(app).work.get().unwrap().left() != moved {
            break;
        }
    }
    let keyed = root.read(app).work.get().unwrap().left();
    assert_eq!(keyed - moved, px(16.), "arrow key did not move the edge");

    // A split stacked below the work resizes along its own axis.
    root.update(app, |v, _| {
        v.intent.split_open = true;
        v.intent.split_ratio = 0.5;
    });
    settle(w, app);
    let lower = root.read(app).lower.get().unwrap();
    assert!(lower.top() > root.read(app).work.get().unwrap().top() + px(100.));
    let grab = point(lower.center().x, lower.top() - px(3.));
    press(w, app, grab, MouseButton::Left);
    pointer(w, app, grab - point(px(0.), px(50.)), true);
    release(w, app, grab - point(px(0.), px(50.)), MouseButton::Left);
    settle(w, app);
    let risen = lower.top() - root.read(app).lower.get().unwrap().top();
    assert!((risen - px(50.)).abs() < px(1.5), "split moved {risen:?}");
    root.update(app, |v, _| v.intent.split_open = false);
    settle(w, app);

    // A dialog also covers a popover the work left open.
    root.update(app, |v, cx| v.popover.open(w, cx));
    settle(w, app);
    let card = root.read(app).card.get().unwrap().center();
    click(w, app, card);
    assert_eq!(root.read(app).card_clicks, 1);
    root.update(app, |v, cx| v.modal.open(w, cx));
    settle(w, app);
    click(w, app, card);
    assert_eq!(root.read(app).card_clicks, 1, "popover covered the dialog");
}

fn main() {
    let passed = Rc::new(Cell::new(false));
    let result = passed.clone();
    gpui_platform::headless()
        .with_assets(IconAssets)
        .run(move |cx: &mut App| {
            let opening = cx.open_window(
                AppWindowSpec::standard("org.babydragon.surfaces.check")
                    .unwrap()
                    .options(cx, None),
                |_, cx| cx.new(Fixture::new),
            );
            cx.spawn(async move |cx| {
                let handle = opening.await.unwrap();
                cx.update(|app| {
                    app.update_window(handle.into(), |root, w, app| {
                        run(w, app, root.downcast::<Fixture>().unwrap());
                        result.set(true);
                        w.remove_window();
                    })
                    .unwrap();
                });
                cx.update(|app| app.quit());
            })
            .detach();
        });
    assert!(passed.get(), "surface interaction check did not finish");
    println!(
        "PASS attached popover and menus, outside clicks, live modal background, resizing, and header under pressure"
    );
}
