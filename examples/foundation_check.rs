//! Exercise the actual GPUI adapters on a private headless platform. No real
//! desktop, clipboard, input device, GPU or user files are used.
use bd_gui::{
    ActionAvailability, AppWindowSpec, ButtonVariant, PopoverPlacement, PopupMenu,
    PresentationMode, TextField, action_button, keyboard_group, list_row, pill, segmented_control,
    select_field, toggle_row, tool,
};
use gpui::{
    App, AppContext, Context, Entity, EntityInputHandler, Focusable, KeyDownEvent, KeyUpEvent,
    Keystroke, PlatformInput, Window, div, prelude::*,
};
use std::{
    cell::{Cell, RefCell},
    rc::Rc,
};

struct Fixture {
    field: Entity<TextField>,
    second: Entity<TextField>,
    select: PopupMenu,
    activations: Rc<Cell<u32>>,
}

impl gpui::Render for Fixture {
    fn render(&mut self, window: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        let ready = self.activations.clone();
        let disabled = self.activations.clone();
        let toggle = self.activations.clone();
        let select = self.activations.clone();
        let row = self.activations.clone();
        let toolbar = self.activations.clone();
        let pill_action = self.activations.clone();
        keyboard_group(div())
            .size_full()
            .flex()
            .flex_col()
            .gap_2()
            .p_4()
            .child(self.field.clone())
            .child(self.second.clone())
            .child(action_button(
                "ready",
                "Ready",
                ButtonVariant::Primary,
                ActionAvailability::Ready,
                move |_, _, _| ready.set(ready.get() + 1),
            ))
            .child(
                toggle_row("toggle", "Fixture switch", false)
                    .on_click(move |_, _, _| toggle.set(toggle.get() + 1)),
            )
            .child(select_field(
                &self.select,
                window,
                "select",
                "Fixture selector",
                &["One".into(), "Two".into()],
                0,
                move |_, _| select.set(select.get() + 1),
                |_, _, _| {},
            ))
            .child(
                list_row("list", false)
                    .child("Fixture row")
                    .on_click(move |_, _, _| row.set(row.get() + 1)),
            )
            .child(
                tool("tool", "Fixture toolbar", false, div().child("+"))
                    .on_click(move |_, _, _| toolbar.set(toolbar.get() + 1)),
            )
            .child(
                pill("pill", "Fixture pill", false)
                    .on_click(move |_, _, _| pill_action.set(pill_action.get() + 1)),
            )
            // Two groups with the same labels: every segment must stay its own tab stop.
            .children(["segments-a", "segments-b"].map(|id| {
                let count = self.activations.clone();
                segmented_control(
                    id,
                    &["One", "Two"],
                    0,
                    PresentationMode::Detailed,
                    move |_, _, _| count.set(count.get() + 1),
                )
            }))
            .child(action_button(
                "disabled",
                "Disabled",
                ButtonVariant::Secondary,
                ActionAvailability::Disabled,
                move |_, _, _| disabled.set(disabled.get() + 100),
            ))
    }
}

fn press(window: &mut Window, app: &mut App, key: &'static str) {
    let stroke = Keystroke::parse(key).unwrap();
    window.dispatch_event(
        PlatformInput::KeyDown(KeyDownEvent {
            keystroke: stroke.clone(),
            is_held: false,
            prefer_character_input: false,
        }),
        app,
    );
    window.dispatch_event(PlatformInput::KeyUp(KeyUpEvent { keystroke: stroke }), app);
}

fn main() {
    let percent = std::env::args()
        .nth(1)
        .map_or(100, |arg| arg.parse::<u16>().unwrap());
    let scale = bd_gui::FontScale::new(percent).unwrap();
    let directory = std::env::temp_dir().join(format!(
        "bd-gui-scaled-foundation_check-{}",
        std::process::id()
    ));
    std::fs::create_dir(&directory).unwrap();
    let store = bd_theme::settings::ThemeStore::at(directory.join("settings.json"));
    store.write_font_scale(scale).unwrap();
    let passed = Rc::new(Cell::new(false));
    let result = passed.clone();
    gpui_platform::headless().run(move |cx: &mut App| {
        bd_gui::start_theme_sync_with_store(cx, store, bd_gui::DesktopTheme::Vesper, None);
        assert_eq!(bd_gui::active_font_scale(), scale);
        let activations = Rc::new(Cell::new(0));
        let c = activations.clone();
        let slot = Rc::new(RefCell::new(None));
        let field_slot = slot.clone();
        let window = cx.open_window(
            AppWindowSpec::standard("org.babydragon.foundation.check")
                .unwrap()
                .options(cx),
            move |_, cx| {
                let field = cx.new(|cx| {
                    TextField::try_new("Synthetic field", "Input…", "abc", 64, cx).unwrap()
                });
                let second = cx.new(|cx| {
                    TextField::try_new("Second field", "Other input…", "z", 64, cx).unwrap()
                });
                *field_slot.borrow_mut() = Some((field.clone(), second.clone()));
                cx.new(|cx| Fixture {
                    field,
                    second,
                    select: PopupMenu::new(PopoverPlacement::BelowStart, 180., cx),
                    activations: c,
                })
            },
        );
        cx.spawn(async move |cx| {
            let handle = window.await.expect("headless window");
            let (field, second) = slot.borrow_mut().take().unwrap();
            cx.update(|app| {
                app.update_window(handle.into(), |_, window, app| {
                    let focus = field.read(app).focus_handle(app);
                    window.focus(&focus, app);
                    window.draw(app).clear(app);
                    field.update(app, |f, cx| {
                        f.set_selected_text_range(1..2, window, cx);
                        f.replace_and_mark_text_in_range(None, "か", None, window, cx);
                        assert_eq!(f.text(), "abc");
                    });
                    window.draw(app).clear(app);
                    press(window, app, "tab");
                    press(window, app, "enter");
                    assert!(focus.is_focused(window));
                    assert_eq!(activations.get(), 0);
                    field.update(app, |f, cx| {
                        assert_eq!(f.marked_text_range(window, cx), Some(1..2));
                        let bounds = f
                            .bounds_for_range(1..2, gpui::Bounds::default(), window, cx)
                            .unwrap();
                        assert!(
                            (f32::from(bounds.size.height) - 22. * scale.factor()).abs() < 0.01
                        );
                        f.replace_text_in_range(None, "かな", window, cx);
                        assert_eq!(f.text(), "aかなc");
                    });
                    window.draw(app).clear(app);
                    let _ = window.dispatch_keystroke(Keystroke::parse("x").unwrap(), app);
                    assert_eq!(field.read(app).text(), "aかなxc");
                    window.draw(app).clear(app);
                    press(window, app, "tab");
                    window.draw(app).clear(app);
                    assert!(!focus.is_focused(window));
                    assert!(second.read(app).focus_handle(app).is_focused(window));
                    let _ = window.dispatch_keystroke(Keystroke::parse("y").unwrap(), app);
                    assert_eq!(second.read(app).text(), "zy");
                    assert_eq!(field.read(app).text(), "aかなxc");
                    window.draw(app).clear(app);
                    press(window, app, "tab");
                    window.draw(app).clear(app);
                    press(window, app, "enter");
                    window.draw(app).clear(app);
                    assert_eq!(activations.get(), 1);
                    for expected in 2..=10 {
                        press(window, app, "tab");
                        window.draw(app).clear(app);
                        press(window, app, "space");
                        window.draw(app).clear(app);
                        assert_eq!(activations.get(), expected);
                    }
                    press(window, app, "tab");
                    window.draw(app).clear(app);
                    assert!(focus.is_focused(window));
                    result.set(true);
                    window.remove_window();
                })
            })
            .unwrap();
            cx.update(|app| app.quit());
        })
        .detach();
    });
    std::fs::remove_dir_all(directory).unwrap();
    assert!(passed.get(), "headless foundation check did not finish");
    println!(
        "Headless paint, UTF-16 preedit/commit, keyboard activation and disabled traversal passed."
    );
}
