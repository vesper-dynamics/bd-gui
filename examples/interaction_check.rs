//! Private native GPUI smoke: modal focus, virtual rows and shared command activation.
use bd_gui::{
    ActionAvailability, AppWindowSpec, ButtonVariant, ModalScope, TextField, action_button,
    keyboard_group, list_row, virtual_list,
};
use gpui::{
    App, AppContext, Context, Entity, Focusable, KeyDownEvent, KeyUpEvent, Keystroke,
    PlatformInput, UniformListScrollHandle, Window, div, prelude::*,
};
use std::{cell::Cell, rc::Rc};

struct Fixture {
    modal: ModalScope,
    field: Entity<TextField>,
    rows: Rc<Cell<usize>>,
    scroll: UniformListScrollHandle,
    activated: usize,
}
impl gpui::Render for Fixture {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        if self.modal.is_open() {
            return self.modal.dialog(
                "Synthetic modal",
                400.,
                action_button(
                    "finish",
                    "Finish",
                    ButtonVariant::Primary,
                    ActionAvailability::Ready,
                    cx.listener(|this, _, w, cx| {
                        this.activated += 1;
                        this.modal.close(w, cx);
                        cx.notify();
                    }),
                ),
                cx.listener(|this, _, w, cx| {
                    this.modal.close(w, cx);
                    cx.notify();
                }),
            );
        }
        let count = self.rows.clone();
        keyboard_group(div())
            .size_full()
            .flex()
            .flex_col()
            .child(self.field.clone())
            .child(div().flex_1().child(virtual_list(
                "rows",
                1_000_000,
                &self.scroll,
                move |i, _, _| {
                    count.set(count.get() + 1);
                    list_row(("row", i), false)
                        .h(bd_gui::scale_font(gpui::px(28.)))
                        .child(format!("Row {i}"))
                },
            )))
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
    let passed = Rc::new(Cell::new(false));
    let result = passed.clone();
    gpui_platform::headless().run(move |cx: &mut App| {
        let opening = cx.open_window(
            AppWindowSpec::standard("org.babydragon.interaction.check")
                .unwrap()
                .options(cx),
            |_, cx| {
                cx.new(|cx| Fixture {
                    modal: ModalScope::new(cx),
                    field: cx.new(|cx| {
                        TextField::try_new("Background", "", "unchanged", 64, cx).unwrap()
                    }),
                    rows: Rc::new(Cell::new(0)),
                    scroll: UniformListScrollHandle::new(),
                    activated: 0,
                })
            },
        );
        cx.spawn(async move |cx| {
            let handle = opening.await.unwrap();
            cx.update(|app| {
                app.update_window(handle.into(), |root, w, app| {
                    let root = root.downcast::<Fixture>().unwrap();
                    let field = root.read(app).field.clone();
                    let focus = field.read(app).focus_handle(app);
                    w.focus(&focus, app);
                    w.draw(app).clear(app);
                    let painted = root.read(app).rows.get();
                    assert!(
                        painted > 0 && painted < 256,
                        "virtual list painted {painted} rows"
                    );
                    root.update(app, |this, cx| {
                        this.modal.open(w, cx);
                        cx.notify();
                    });
                    w.draw(app).clear(app);
                    assert!(!focus.is_focused(w));
                    press(w, app, "x");
                    assert_eq!(field.read(app).text(), "unchanged");
                    press(w, app, "tab");
                    w.draw(app).clear(app);
                    press(w, app, "enter");
                    w.draw(app).clear(app);
                    assert_eq!(root.read(app).activated, 1);
                    assert!(!root.read(app).modal.is_open());
                    assert!(focus.is_focused(w));
                    root.update(app, |this, cx| {
                        this.modal.open(w, cx);
                        cx.notify();
                    });
                    w.draw(app).clear(app);
                    press(w, app, "escape");
                    w.draw(app).clear(app);
                    assert!(!root.read(app).modal.is_open());
                    assert_eq!(root.read(app).activated, 1);
                    assert!(focus.is_focused(w));
                    result.set(true);
                    w.remove_window();
                })
                .unwrap();
            });
            cx.update(|app| app.quit());
        })
        .detach();
    });
    assert!(passed.get(), "interaction smoke did not finish");
    println!(
        "Private GPUI modal focus and cancellation, one million virtual rows and activation passed."
    );
}
