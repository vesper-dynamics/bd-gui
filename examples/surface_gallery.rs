//! A single editable work surface with an inspector that grows and recedes.
//! Run with `cargo run --locked --example surface_gallery`.
use bd_gui::{
    Icon, Role, SurfaceSide, TextField, WorkSurface, canvas_bg, color, icon_button,
    prelude::*,
    ui::{Context, Entity, IntoElement, Render, ScrollHandle, Window, div, px},
};

struct Gallery {
    surface: WorkSurface,
    inspector: bool,
    field: Entity<TextField>,
    scroll: ScrollHandle,
}

impl Gallery {
    fn new(cx: &mut Context<Self>) -> Self {
        let field = cx.new(|cx| {
            TextField::try_new("Title", "Untitled", "A quiet workspace", 4096, cx)
                .expect("fixture text")
        });
        cx.observe(&field, |_, _, cx| cx.notify()).detach();
        Self {
            surface: WorkSurface::new(SurfaceSide::Trailing, 300., 320.),
            inspector: false,
            field,
            scroll: ScrollHandle::new(),
        }
    }
}

impl Render for Gallery {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let work = div()
            .size_full()
            .flex()
            .flex_col()
            .gap_4()
            .p_6()
            .bg(canvas_bg())
            .child(div().text_xl().child("Working document"))
            .child(self.field.clone())
            .child(
                div()
                    .id("work-scroll")
                    .flex_1()
                    .min_h(px(0.))
                    .overflow_y_scroll()
                    .track_scroll(&self.scroll)
                    .children((1..=60).map(|i| {
                        div()
                            .py_2()
                            .border_b_1()
                            .border_color(color(Role::Border).opacity(0.3))
                            .child(format!("Paragraph {i} · Scroll and open the inspector."))
                    })),
            );
        let toggle = icon_button(
            "inspector-toggle",
            Icon::PanelRight,
            if self.inspector {
                "Close inspector"
            } else {
                "Open inspector"
            },
            self.inspector,
        )
        .on_click(cx.listener(|this, _, _, cx| {
            this.inspector = !this.inspector;
            cx.notify();
        }));
        let inspector = div()
            .w_full()
            .h_full()
            .flex()
            .flex_col()
            .gap_3()
            .p_4()
            .text_color(color(Role::Body))
            .child(div().text_lg().child("Details"))
            .child(div().text_color(color(Role::Muted)).child("Document title"))
            .child(self.field.read(cx).text().to_owned())
            .child(div().text_color(color(Role::Muted)).child("60 paragraphs"));
        let content = self.surface.render(
            window,
            self.inspector,
            bd_gui::motion::MotionPolicy::standard(),
            work,
            toggle,
            inspector,
        );
        let client = bd_gui::is_client_decorated(window);
        let header = bd_gui::titlebar_shell()
            .child(bd_gui::drag_spacer(client))
            .child(bd_gui::header_window_buttons(window, |_, w, _| {
                w.remove_window()
            }));
        bd_gui::window_frame(window)
            .flex()
            .flex_col()
            .child(header)
            .child(
                div()
                    .flex_1()
                    .min_h(px(0.))
                    .overflow_hidden()
                    .child(content),
            )
            .children(bd_gui::resize_grips(window))
    }
}

fn main() {
    let spec = bd_gui::AppWindowSpec::standard("org.babydragon.surface-gallery")
        .expect("valid gallery ID")
        .with_title("Work surface")
        .with_transparent(true);
    bd_gui::RuntimeApp::new().run_window(spec, |_, cx| Gallery::new(cx));
}
