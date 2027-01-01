//! Private GPUI interaction fixture for the shared inline header menu.
use bd_gui::{
    AppWindowSpec, HeaderMenuIntent, HeaderMenuState, IconAssets, header_menu_region,
    keyboard_group, titlebar_shell,
};
use gpui::{
    App, AppContext, Bounds, Context, FocusHandle, KeyDownEvent, Keystroke, MouseButton,
    MouseDownEvent, MouseMoveEvent, MouseUpEvent, Pixels, PlatformInput, Window, canvas, div,
    point, prelude::*, px,
};
use std::{cell::Cell, rc::Rc};

struct Fixture {
    menu: HeaderMenuState,
    focus: FocusHandle,
    sibling: Rc<Cell<Bounds<Pixels>>>,
    original_clicks: usize,
}
impl Fixture {
    fn intent(&mut self, intent: HeaderMenuIntent, window: &mut Window, cx: &mut Context<Self>) {
        if self.menu.apply(intent) {
            window.focus(&self.focus, cx);
        }
        cx.notify();
    }
}
impl gpui::Render for Fixture {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let sibling = self.sibling.clone();
        keyboard_group(div())
            .size_full()
            .track_focus(&self.focus)
            .child(
                titlebar_shell()
                    .child(header_menu_region(
                        "fixture-menu",
                        px(160.),
                        &self.menu,
                        &["File", "Edit", "View"],
                        bd_gui::icon_button(
                            "original",
                            bd_gui::Icon::Files,
                            "Original action",
                            false,
                        )
                        .on_click(cx.listener(|v, _, _, cx| {
                            v.original_clicks += 1;
                            cx.notify();
                        })),
                        cx.listener(|v, intent, window, cx| v.intent(*intent, window, cx)),
                    ))
                    .child(
                        canvas(move |bounds, _, _| sibling.set(bounds), |_, (), _, _| {})
                            .w(px(80.))
                            .h(px(32.)),
                    ),
            )
    }
}

fn move_pointer(w: &mut Window, app: &mut App, x: f32) {
    w.dispatch_event(
        PlatformInput::MouseMove(MouseMoveEvent {
            position: point(px(x), px(21.)),
            ..Default::default()
        }),
        app,
    );
    w.draw(app).clear(app);
}
fn click(w: &mut Window, app: &mut App, x: f32) {
    move_pointer(w, app, x);
    let position = point(px(x), px(21.));
    w.dispatch_event(
        PlatformInput::MouseDown(MouseDownEvent {
            position,
            button: MouseButton::Left,
            click_count: 1,
            ..Default::default()
        }),
        app,
    );
    w.dispatch_event(
        PlatformInput::MouseUp(MouseUpEvent {
            position,
            button: MouseButton::Left,
            click_count: 1,
            ..Default::default()
        }),
        app,
    );
    w.draw(app).clear(app);
}

fn main() {
    let passed = Rc::new(Cell::new(false));
    let result = passed.clone();
    gpui_platform::headless()
        .with_assets(IconAssets)
        .run(move |cx: &mut App| {
            let opening = cx.open_window(
                AppWindowSpec::standard("org.babydragon.headermenu.check")
                    .unwrap()
                    .options(cx, None),
                |_, cx| {
                    cx.new(|cx| Fixture {
                        menu: HeaderMenuState::default(),
                        focus: cx.focus_handle(),
                        sibling: Rc::new(Cell::new(Bounds::default())),
                        original_clicks: 0,
                    })
                },
            );
            cx.spawn(async move |cx| {
                let handle = opening.await.unwrap();
                cx.update(|app| {
                    app.update_window(handle.into(), |root, w, app| {
                        let root = root.downcast::<Fixture>().unwrap();
                        let focus = root.read(app).focus.clone();
                        w.focus(&focus, app);
                        w.draw(app).clear(app);
                        let sibling = root.read(app).sibling.get();
                        assert!(sibling.size.width > px(0.));
                        click(w, app, 24.);
                        assert!(root.read(app).menu.is_expanded());
                        assert_eq!(root.read(app).sibling.get(), sibling);
                        click(w, app, 62.);
                        assert_eq!(root.read(app).menu.active_group, Some(0));
                        assert_eq!(root.read(app).original_clicks, 0);
                        move_pointer(w, app, 103.);
                        assert_eq!(root.read(app).menu.active_group, Some(1));
                        w.dispatch_event(
                            PlatformInput::KeyDown(KeyDownEvent {
                                keystroke: Keystroke::parse("escape").unwrap(),
                                is_held: false,
                                prefer_character_input: false,
                            }),
                            app,
                        );
                        w.draw(app).clear(app);
                        assert!(!root.read(app).menu.is_expanded());
                        assert!(focus.is_focused(w));
                        assert_eq!(root.read(app).sibling.get(), sibling);
                        click(w, app, 62.);
                        assert_eq!(root.read(app).original_clicks, 1);
                        result.set(true);
                        w.remove_window();
                    })
                    .unwrap();
                });
                cx.update(|app| app.quit());
            })
            .detach();
        });
    assert!(passed.get(), "header menu smoke did not finish");
    println!(
        "PASS shared header menu expansion, hover, Escape, focus and unchanged neighbouring placement"
    );
}
