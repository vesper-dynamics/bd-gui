//! Opt-in, synthetic desktop panel demo. An ordinary preview is the default;
//! --layer-panel requests a non-reserving Wayland layer, never a login/session change.
use bd_gui::{
    ActionAvailability, AppWindowSpec, ButtonVariant, DesktopRole, DesktopSurface, Edge, Role,
    TextField, action_button, banner, card, color, keyboard_group, row, section_label,
};
use gpui::{App, Context, Entity, Window, div, prelude::*, px};

struct DesktopPreview {
    query: Entity<TextField>,
    layer: bool,
    opened: bool,
}

impl gpui::Render for DesktopPreview {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let panel = row()
            .w_full()
            .h(px(44.))
            .px_3()
            .bg(color(Role::Panel))
            .child(action_button(
                "launcher",
                "Launcher",
                ButtonVariant::Primary,
                if self.layer {
                    ActionAvailability::Disabled
                } else {
                    ActionAvailability::Ready
                },
                cx.listener(|host, _, _, cx| {
                    host.opened = !host.opened;
                    cx.notify();
                }),
            ))
            .child(div().flex_1().child("Baby Dragon · synthetic workspace"))
            .child(action_button(
                "close",
                "Close demo",
                ButtonVariant::Secondary,
                ActionAvailability::Ready,
                |_, window, _| window.remove_window(),
            ));
        keyboard_group(div()).size_full().flex().flex_col().bg(bd_gui::canvas_bg()).text_color(color(Role::Body))
            .child(panel)
            .when(!self.layer, |root| root.child(div().flex_1().p_5()
                .child(card().p_4().max_w(px(480.)).flex().flex_col().gap_3()
                    .child(section_label("Desktop shell preview"))
                    .child(banner("Only synthetic layout; no applications or system services are launched.", Role::Info))
                    .when(self.opened, |panel| panel.child(self.query.clone())
                        .child(format!("Filter: {}",self.query.read(cx).text()))))))
    }
}

fn main() {
    let args: Vec<_> = std::env::args().skip(1).collect();
    if args.iter().any(|a| a == "--help") {
        println!(
            "desktop_surface [--layer-panel]\nDefault: ordinary application preview. --layer-panel: explicit non-reserving Wayland layer."
        );
        return;
    }
    if args.iter().any(|a| a != "--layer-panel") {
        eprintln!("Unknown option; use --help");
        std::process::exit(2);
    }
    let layer = args.iter().any(|a| a == "--layer-panel");
    bd_gui::application().run(move |cx: &mut App| {
        cx.on_window_closed(|cx, _| cx.quit()).detach();
        let options = if layer {
            DesktopSurface::try_new(
                "org.babydragon.panel.preview",
                DesktopRole::Panel {
                    edge: Edge::Top,
                    thickness: 44.,
                    reserve_space: false,
                },
            )
            .and_then(|surface| surface.options(None))
            .expect("layer request")
        } else {
            AppWindowSpec::standard("org.babydragon.desktop.preview")
                .expect("valid ID")
                .options(cx)
        };
        let opening = cx.open_window(options, move |window, cx| {
            window.set_window_title("Baby Dragon desktop preview");
            cx.new(|cx| {
                let query = cx.new(|cx| {
                    TextField::try_new(
                        "Launcher search",
                        "Filter synthetic applications…",
                        "",
                        256,
                        cx,
                    )
                    .unwrap()
                });
                cx.observe(&query, |_, _, cx| cx.notify()).detach();
                DesktopPreview {
                    query,
                    layer,
                    opened: true,
                }
            })
        });
        cx.spawn(async move |cx| match opening.await {
            Ok(_) if !layer => cx.update(|cx| cx.activate(true)),
            Ok(_) => {}
            Err(err) => {
                eprintln!("Cannot open desktop preview: {err}");
                cx.update(|cx| cx.quit());
            }
        })
        .detach();
    });
}
