//! Shared GPUI presentation for Baby Dragon.
#![deny(missing_docs)]
pub use bd_theme::Role;
use gpui::{
    App, Bounds, Div, Hsla, Stateful, WindowBounds, WindowOptions, div, prelude::*, px, rgb, size,
};

/// Native application with the Linux window backends enabled.
pub fn application() -> gpui::Application {
    gpui_platform::application()
}

/// Center the initial window and leave resizing to the desktop.
pub fn window_options(cx: &App) -> WindowOptions {
    WindowOptions {
        window_bounds: Some(WindowBounds::Windowed(Bounds::centered(
            None,
            size(px(1240.), px(760.)),
            cx,
        ))),
        window_min_size: Some(size(px(480.), px(400.))),
        ..Default::default()
    }
}

/// Resolve shared semantic roles for the warm plum-charcoal desktop palette.
pub fn color(role: Role) -> Hsla {
    use Role::*;
    rgb(match role {
        Panel => 0x1a161c,
        Raised => 0x252029,
        Hover | Pressed => 0x332b38,
        Border | Grid => 0x3e3543,
        Muted | Comment | Gutter | Disabled => 0xa398ab,
        Focus | FocusMatch => 0x5c4456,
        Accent | Active | Info | Caret | Keyword | Match | Series1 => 0xd2a8e8,
        Literal | Success | Series2 => 0x8adebf,
        Alert | Changed | Series3 => 0xffcb8f,
        Diagnostic | Error | Series4 => 0xff98a4,
        Code | Body => 0xf2edf6,
    })
    .into()
}

/// Deep recessed canvas surface behind framed panels and cards.
pub fn canvas_bg() -> Hsla {
    rgb(0x131116).into()
}

/// Focus-switcher segment control for switching primary workspace representations.
pub fn pill(id: &'static str, label: &'static str, selected: bool) -> Stateful<Div> {
    div()
        .id(id)
        .role(gpui::Role::Button)
        .aria_label(label)
        .aria_selected(selected)
        .flex_none()
        .px_3()
        .py(px(3.))
        .rounded_md()
        .cursor_pointer()
        .text_size(px(12.5))
        .line_height(px(18.))
        .when(selected, |style| {
            style
                .bg(color(Role::Focus))
                .text_color(color(Role::Body))
                .shadow_sm()
        })
        .when(!selected, |style| {
            style
                .text_color(color(Role::Muted))
                .hover(|h| h.bg(color(Role::Hover)).text_color(color(Role::Body)))
        })
        .child(label)
}

/// Recessed segmented-control track holding mutually exclusive focus pills.
pub fn segmented_track() -> Div {
    div()
        .flex()
        .items_center()
        .gap(px(2.))
        .p(px(3.))
        .rounded_lg()
        .bg(canvas_bg())
        .border_1()
        .border_color(color(Role::Border))
}

/// Quiet hairline-bordered card container for peripheral and detail regions.
pub fn card() -> Div {
    div()
        .rounded_xl()
        .border_1()
        .border_color(color(Role::Border))
        .bg(color(Role::Panel))
}

/// Subtle uppercase-style section label for settings and peripheral groups.
pub fn section_label(label: impl Into<gpui::SharedString>) -> Div {
    div()
        .text_size(px(12.))
        .text_color(color(Role::Muted))
        .child(label.into())
}

/// Compact rounded metadata badge.
pub fn badge(label: impl Into<gpui::SharedString>, emphasized: bool) -> Div {
    div()
        .flex_none()
        .px_2()
        .py(px(2.))
        .rounded_md()
        .text_size(px(11.))
        .line_height(px(15.))
        .when(emphasized, |d| {
            d.bg(color(Role::Focus)).text_color(color(Role::Accent))
        })
        .when(!emphasized, |d| {
            d.bg(color(Role::Raised)).text_color(color(Role::Muted))
        })
        .child(label.into())
}

/// Horizontal control group.
pub fn row() -> Div {
    div().flex().items_center().gap_2()
}

/// Labeled action surface. Hosts attach listeners and keyboard actions.
pub fn button(id: &'static str, label: &'static str, selected: bool) -> Stateful<Div> {
    div()
        .id(id)
        .role(gpui::Role::Button)
        .aria_label(label)
        .flex_none()
        .px_3()
        .py_1()
        .rounded_md()
        .cursor_pointer()
        .text_size(px(14.))
        .line_height(px(22.))
        .when(selected, |style| {
            style.bg(color(Role::Focus)).text_color(color(Role::Accent))
        })
        .when(!selected, |style| style.text_color(color(Role::Muted)))
        .hover(|style| style.bg(color(Role::Hover)).text_color(color(Role::Body)))
        .child(label)
}

/// Request a host-drawn title strip on Linux. Check the negotiated decorations
/// before drawing controls. Other platforms retain their native frame.
pub fn client_window(cx: &App) -> WindowOptions {
    let options = window_options(cx);
    #[cfg(target_os = "linux")]
    let options = WindowOptions {
        window_decorations: Some(gpui::WindowDecorations::Client),
        ..options
    };
    options
}

struct Hint(&'static str);
impl Render for Hint {
    fn render(&mut self, _: &mut gpui::Window, _: &mut Context<Self>) -> impl IntoElement {
        div()
            .rounded_md()
            .border_1()
            .border_color(color(Role::Border))
            .bg(color(Role::Raised))
            .px_2()
            .py_1()
            .shadow_md()
            .text_size(px(12.))
            .text_color(color(Role::Body))
            .child(self.0)
    }
}

/// Compact action with an accessible name, hover hint and host-supplied artwork.
pub fn tool(
    id: &'static str,
    hint: &'static str,
    selected: bool,
    icon: impl IntoElement,
) -> Stateful<Div> {
    div()
        .id(id)
        .role(gpui::Role::Button)
        .aria_label(hint)
        .aria_selected(selected)
        .tooltip(move |_, cx| cx.new(|_| Hint(hint)).into())
        .flex_none()
        .flex()
        .justify_center()
        .items_center()
        .rounded_md()
        .w(px(30.))
        .h(px(26.))
        .cursor_pointer()
        .when(selected, |d| d.bg(color(Role::Focus)))
        .hover(|d| d.bg(color(Role::Hover)))
        .child(icon)
}

/// Overlay grips for a client-decorated, resizable window. Add after the content
/// so that only the outer four logical pixels intercept pointer events.
pub fn resize_grips(window: &gpui::Window) -> Vec<Div> {
    use gpui::{CursorStyle::*, MouseButton, ResizeEdge::*};
    if !matches!(
        window.window_decorations(),
        gpui::Decorations::Client { .. }
    ) || window.is_maximized()
        || window.is_fullscreen()
        || !window.is_resizable()
    {
        return Vec::new();
    }
    let thin = px(4.);
    let corner = px(9.);
    [
        Top,
        Bottom,
        Left,
        Right,
        TopLeft,
        BottomRight,
        BottomLeft,
        TopRight,
    ]
    .into_iter()
    .map(|edge| {
        let d = div().absolute().occlude();
        let d = match edge {
            Top => d.top_0().w_full().h(thin).cursor(ResizeUpDown),
            Bottom => d.bottom_0().w_full().h(thin).cursor(ResizeUpDown),
            Left => d.left_0().h_full().w(thin).cursor(ResizeLeftRight),
            Right => d.right_0().h_full().w(thin).cursor(ResizeLeftRight),
            TopLeft => d
                .left_0()
                .top_0()
                .size(corner)
                .cursor(ResizeUpLeftDownRight),
            BottomRight => d
                .right_0()
                .bottom_0()
                .size(corner)
                .cursor(ResizeUpLeftDownRight),
            TopRight => d
                .right_0()
                .top_0()
                .size(corner)
                .cursor(ResizeUpRightDownLeft),
            BottomLeft => d
                .left_0()
                .bottom_0()
                .size(corner)
                .cursor(ResizeUpRightDownLeft),
        };
        d.on_mouse_down(MouseButton::Left, move |_, window, cx| {
            window.start_window_resize(edge);
            cx.stop_propagation();
        })
    })
    .collect()
}

/// Fit two optional side panels while retaining the requested minimum center.
/// Widths include each panel's grip. The end panel wins when both cannot fit.
pub fn panel_widths(total: f32, center: f32, start: Option<f32>, end: Option<f32>) -> (f32, f32) {
    let available = (total - center).max(0.);
    let left = start
        .filter(|_| available >= 160.)
        .map_or(0., |w| w.clamp(160., available));
    let right = end
        .filter(|_| available >= 280.)
        .map_or(0., |w| w.clamp(280., available));
    if left + right <= available {
        return (left, right);
    }
    if available < 440. {
        return (0., right);
    }
    let right = right.min(available - 160.);
    (left.min(available - right), right)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn shrinking_preserves_center_and_never_opens_a_hidden_panel() {
        for width in 480..1600 {
            let (l, r) = panel_widths(width as f32, 320., Some(260.), Some(490.));
            assert!(l + r <= width as f32 - 320.);
            assert!(l == 0. || l >= 160.);
            assert!(r == 0. || r >= 280.);
        }
        assert_eq!(panel_widths(800., 320., None, Some(450.)), (0., 450.));
    }
}
