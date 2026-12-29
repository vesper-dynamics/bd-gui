//! Window chrome, responsive side-panel clamping, rails, headers, and splitters.
use crate::{
    controls::{card, row},
    theme::{TypeScale, color},
};
use bd_theme::Role;
use gpui::{CursorStyle, Div, MouseButton, SharedString, Window, div, prelude::*, px};

/// 1px vertical border divider.
pub fn divider_v() -> Div {
    div()
        .w(px(1.))
        .h_full()
        .flex_none()
        .bg(color(Role::Border).opacity(0.48))
}

/// 1px horizontal border divider.
pub fn divider_h() -> Div {
    div()
        .h(px(1.))
        .w_full()
        .flex_none()
        .bg(color(Role::Border).opacity(0.48))
}

/// Flexible titlebar spacer that delegates window move/zoom/menu to the compositor
/// without swallowing clicks on sibling titlebar buttons.
pub fn drag_spacer(client_decorations: bool) -> Div {
    div()
        .flex_1()
        .min_w(px(12.))
        .h_full()
        .when(client_decorations, |d| {
            d.on_mouse_down(MouseButton::Left, |event, window, _| {
                if event.click_count == 2 {
                    window.zoom_window();
                } else {
                    window.start_window_move();
                }
            })
            .on_mouse_down(MouseButton::Right, |e, w, _| w.show_window_menu(e.position))
        })
}

/// Height of a compact unified app header, in logical pixels.
pub const HEADER_HEIGHT: f32 = 42.;

/// Standard trailing window actions for a client-decorated unified header.
/// The host supplies its close policy (for example, an unsaved-document
/// check); server-decorated windows retain their compositor controls.
pub fn header_window_buttons(
    window: &Window,
    close: impl Fn(&gpui::ClickEvent, &mut Window, &mut gpui::App) + 'static,
) -> Div {
    let client = matches!(
        window.window_decorations(),
        gpui::Decorations::Client { .. }
    );
    let controls = window.window_controls();
    let maximized = window.is_maximized();
    row().flex_none().gap_1().when(client, |d| {
        d.when(controls.minimize, |d| {
            d.child(
                crate::icon_button("win-min", crate::Icon::Minimize, "Minimize", false)
                    .on_click(|_, w, _| w.minimize_window()),
            )
        })
        .when(controls.maximize, |d| {
            d.child(
                crate::icon_button(
                    "win-max",
                    if maximized {
                        crate::Icon::Restore
                    } else {
                        crate::Icon::Maximize
                    },
                    "Maximize / restore",
                    false,
                )
                .on_click(|_, w, _| w.zoom_window()),
            )
        })
        .child(crate::icon_button("win-close", crate::Icon::Close, "Close", false).on_click(close))
    })
}

/// Trailing inset for a menu opened from the last app action before the
/// window controls. Keeps it aligned with its originating button rather
/// than the window close action.
pub fn header_menu_right(window: &Window) -> gpui::Pixels {
    if !matches!(
        window.window_decorations(),
        gpui::Decorations::Client { .. }
    ) {
        return px(8.);
    }
    let controls = window.window_controls();
    let count = 1 + usize::from(controls.minimize) + usize::from(controls.maximize);
    // 30px icon actions, 4px gap, 8px header inset.
    px(8. + 34. * count as f32)
}

/// Standard 42px top titlebar shell with panel surface and bottom hairline border.
pub fn titlebar_shell() -> Div {
    row()
        .flex_none()
        .w_full()
        .h(px(HEADER_HEIGHT))
        .px_2()
        .gap_1()
        .bg(color(Role::Panel))
        .text_size(TypeScale::base())
        .text_color(color(Role::Muted))
        .border_b_1()
        .border_color(color(Role::Border).opacity(0.48))
}

/// Standard 44px vertical left activity rail separating top and bottom icon groups.
pub fn activity_rail() -> Div {
    div()
        .flex_none()
        .w(px(44.))
        .h_full()
        .py_2()
        .bg(color(Role::Panel))
        .border_r_1()
        .border_color(color(Role::Border).opacity(0.48))
        .flex()
        .flex_col()
        .items_center()
        .justify_between()
}

/// Standard 38px hairline-bordered header bar for a workspace pane.
pub fn pane_header(title: impl Into<SharedString>) -> Div {
    row()
        .flex_none()
        .h(px(38.))
        .px_4()
        .justify_between()
        .bg(color(Role::Panel))
        .border_b_1()
        .border_color(color(Role::Border).opacity(0.48))
        .child(
            div()
                .text_size(TypeScale::base())
                .text_color(color(Role::Body))
                .truncate()
                .child(title.into()),
        )
}

/// Interactive 5px vertical resize splitter with hover highlight.
pub fn splitter_v() -> Div {
    div()
        .flex_none()
        .w(px(5.))
        .h_full()
        .border_l_1()
        .border_color(color(Role::Border).opacity(0.48))
        .cursor(CursorStyle::ResizeLeftRight)
        .hover(|d| d.bg(color(Role::Focus)))
}

/// Interactive 5px horizontal resize splitter with hover highlight.
pub fn splitter_h() -> Div {
    div()
        .flex_none()
        .h(px(5.))
        .w_full()
        .border_t_1()
        .border_color(color(Role::Border).opacity(0.48))
        .cursor(CursorStyle::ResizeUpDown)
        .hover(|d| d.bg(color(Role::Focus)))
}

/// Centered empty-state card for uninitialized panels or views.
pub fn empty_state(title: impl Into<SharedString>, subtitle: impl Into<SharedString>) -> Div {
    div()
        .size_full()
        .flex()
        .items_center()
        .justify_center()
        .p_6()
        .child(
            card()
                .p_6()
                .max_w(px(440.))
                .flex()
                .flex_col()
                .gap_3()
                .child(
                    div()
                        .text_size(TypeScale::lg())
                        .text_color(color(Role::Body))
                        .child(title.into()),
                )
                .child(
                    div()
                        .text_size(TypeScale::base())
                        .text_color(color(Role::Muted))
                        .child(subtitle.into()),
                ),
        )
}

/// Overlay grips for a client-decorated, resizable window. Add after the content
/// so that only the outer four logical pixels intercept pointer events.
pub fn resize_grips(window: &Window) -> Vec<Div> {
    use gpui::{CursorStyle::*, ResizeEdge::*};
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
    let finite = |value: f32| if value.is_finite() { value.max(0.) } else { 0. };
    let total = finite(total);
    let center = finite(center).min(total);
    let available = total - center;
    let start = start.filter(|w| w.is_finite());
    let end = end.filter(|w| w.is_finite());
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
