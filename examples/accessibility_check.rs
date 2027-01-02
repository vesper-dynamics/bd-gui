//! Deterministic private Wayland/AT-SPI fixture; no user data.
use bd_gui::{
    ActionAvailability, AppWindowSpec, ButtonVariant, TextField, action_button,
    document::DocumentField, keyboard_group, toggle_row,
};
use gpui::{App, AppContext, Context, Entity, Window, div, prelude::*};

struct Fixture {
    field: Entity<TextField>,
    doc: Entity<DocumentField>,
    count: u32,
}
impl gpui::Render for Fixture {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        keyboard_group(div())
            .p_4()
            .size_full()
            .flex()
            .flex_col()
            .gap_2()
            .child(self.field.clone())
            .child(action_button(
                "ready",
                "Ready action",
                ButtonVariant::Primary,
                ActionAvailability::Ready,
                cx.listener(|this, _, _, cx| {
                    this.count += 1;
                    cx.notify();
                }),
            ))
            .child(action_button(
                "unavailable",
                "Unavailable action",
                ButtonVariant::Secondary,
                ActionAvailability::Disabled,
                |_, _, _| panic!("disabled action"),
            ))
            .child(toggle_row("switch", "Fixture switch", true))
            .child(
                div()
                    .id("status")
                    .role(gpui::Role::Status)
                    .aria_label(format!("Activations: {}", self.count))
                    .child(format!("Activations: {}", self.count)),
            )
            .child(self.doc.clone())
    }
}

fn main() {
    bd_gui::application().run(|app: &mut App| {
        let opening = app.open_window(
            AppWindowSpec::standard("org.babydragon.accessibility.check")
                .unwrap()
                .options(app),
            |window, cx| {
                window.set_window_title("Baby Dragon Accessibility Fixture");
                let field = cx.new(|cx| {
                    TextField::try_new("Search fixture", "", "a😀 e\u{301}", 64, cx).unwrap()
                });
                let doc = cx.new(|cx| {
                    DocumentField::try_new("Document fixture", "first\n😀second", 1024, cx).unwrap()
                });
                cx.new(|_| Fixture {
                    field,
                    doc,
                    count: 0,
                })
            },
        );
        app.spawn(async move |_| {
            opening.await.expect("fixture window");
        })
        .detach();
    });
}
