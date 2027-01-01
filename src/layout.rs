//! Window chrome, responsive side-panel clamping, rails, headers, and splitters.
use crate::{
    controls::{card, row},
    theme::{Shape, TypeScale, color},
};
use bd_theme::Role;
use gpui::{CursorStyle, Div, MouseButton, SharedString, Stateful, Window, div, prelude::*, px};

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

/// Width of a collapsed collapsible-sidebar edge rail, in logical pixels.
pub const SIDEBAR_RAIL_WIDTH: f32 = 40.;

/// Slim edge rail rendered when a collapsible sidebar is collapsed so its toggle
/// remains discoverable in place.
pub fn sidebar_rail(width: f32, toggle: impl gpui::IntoElement) -> Div {
    div()
        .w(px(width))
        .flex_none()
        .h_full()
        .flex()
        .flex_col()
        .items_center()
        .py_1()
        .bg(color(Role::Panel))
        .border_r_1()
        .border_color(color(Role::Border).opacity(0.45))
        .child(toggle)
}

/// Consistent rectangular tab button for unified headers (documents, folders, queues).
pub fn tab_button(
    id: impl Into<gpui::ElementId>,
    label: impl Into<SharedString>,
    active: bool,
) -> Stateful<Div> {
    let text: SharedString = label.into();
    div()
        .id(id)
        .role(gpui::Role::Button)
        .aria_label(text.clone())
        .aria_selected(active)
        .tab_index(0)
        .focus_visible(|d| d.border_1().border_color(color(Role::Accent)))
        .flex_none()
        .max_w(px(175.))
        .truncate()
        .px_2()
        .py(px(3.))
        .rounded_md()
        .cursor_pointer()
        .text_size(px(12.5))
        .when(active, |d| {
            d.bg(color(Role::Focus)).text_color(color(Role::Body))
        })
        .when(!active, |d| {
            d.text_color(color(Role::Muted))
                .hover(|h| h.bg(color(Role::Hover)).text_color(color(Role::Body)))
        })
        .child(text)
}

/// Standard root container for a client-decorated application window with rounded
/// corners when windowed, keyboard focus group, canvas background, and body text color.
pub fn window_frame(window: &Window) -> Div {
    crate::keyboard_group(div().relative())
        .when(
            matches!(
                window.window_decorations(),
                gpui::Decorations::Client { .. }
            ) && !window.is_maximized()
                && !window.is_fullscreen(),
            |d| d.rounded_xl().overflow_hidden(),
        )
        .size_full()
        .bg(crate::canvas_bg())
        .text_color(color(Role::Body))
}

/// Deferred outside-click dismissal backdrop anchored below the unified header.
pub fn header_menu_backdrop(
    on_dismiss: impl Fn(&gpui::MouseDownEvent, &mut Window, &mut gpui::App) + 'static,
) -> impl gpui::IntoElement {
    gpui::deferred(
        div()
            .absolute()
            .left_0()
            .right_0()
            .top(px(HEADER_HEIGHT + 1.))
            .bottom_0()
            .occlude()
            .on_mouse_down(MouseButton::Left, on_dismiss),
    )
}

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

/// Leading inset for a menu opened from an app action, given how many icon
/// actions precede it. App actions lead the header and window controls trail
/// it, so a menu drops directly below the button that opened it.
pub fn header_menu_left(preceding_actions: usize) -> gpui::Pixels {
    // 8px header inset, then 32px icon actions with 4px gaps.
    px(8. + 36. * preceding_actions as f32)
}

/// Document or location text between the leading app actions and the trailing
/// window controls. It fills the free space as a window drag area and drops
/// the start of long text, keeping the end of a path visible.
pub fn header_identity(text: impl Into<SharedString>, client_decorations: bool) -> Div {
    drag_spacer(client_decorations)
        .flex()
        .items_center()
        .px_2()
        .child(
            div()
                .min_w(px(0.))
                .overflow_hidden()
                .whitespace_nowrap()
                .text_ellipsis_start()
                .text_color(color(Role::Body))
                .child(text.into()),
        )
}

/// State for an inline headerbar menu triggered by the hamburger (`Icon::Menu`) control.
///
/// When collapsed, the header shows ordinary app/document context beside the
/// hamburger button. When expanded, named menu groups (such as `File`, `Edit`,
/// `View`) appear inline in the existing header space without adding a permanent
/// menu bar row; dismissing restores the normal header.
#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub struct HeaderMenuState {
    /// Whether the inline menu group strip is currently expanded.
    pub expanded: bool,
    /// Currently open menu group index, if any.
    pub active_group: Option<usize>,
}

impl HeaderMenuState {
    /// Toggle the inline menu strip open or closed.
    pub fn toggle(&mut self) {
        if self.expanded {
            self.dismiss();
        } else {
            self.expanded = true;
            self.active_group = None;
        }
    }

    /// Open a menu group dropdown, or close it if already active.
    pub fn toggle_group(&mut self, index: usize) {
        self.expanded = true;
        if self.active_group == Some(index) {
            self.active_group = None;
        } else {
            self.active_group = Some(index);
        }
    }

    /// Switch the open dropdown on pointer hover only when another group is already open.
    pub fn hover_group(&mut self, index: usize) {
        if self.expanded && self.active_group.is_some() {
            self.active_group = Some(index);
        }
    }

    /// Dismiss any open dropdown and restore the ordinary header context.
    pub fn dismiss(&mut self) {
        self.expanded = false;
        self.active_group = None;
    }

    /// Returns `true` when the inline menu strip is expanded.
    pub const fn is_expanded(&self) -> bool {
        self.expanded
    }
}

/// Inline header menu group trigger (e.g. `File`, `Edit`, `View`) honoring the 3-way state rule.
pub fn header_menu_group_button(
    id: impl Into<gpui::ElementId>,
    label: impl Into<SharedString>,
    active: bool,
) -> Stateful<Div> {
    let text: SharedString = label.into();
    div()
        .id(id)
        .role(gpui::Role::Button)
        .aria_label(text.clone())
        .aria_selected(active)
        .tab_index(0)
        .focus_visible(|d| d.border_2().border_color(color(Role::Accent)))
        .flex_none()
        .px_2()
        .py(px(3.))
        .rounded(Shape::sm())
        .border_1()
        .border_color(if active {
            color(Role::Accent).opacity(0.45)
        } else {
            color(Role::Border).opacity(0.0)
        })
        .when(active, |d| {
            d.bg(color(Role::Focus)).text_color(color(Role::Accent))
        })
        .when(!active, |d| {
            d.text_color(color(Role::Body))
                .hover(|h| h.bg(color(Role::Hover)))
        })
        .cursor_pointer()
        .text_size(TypeScale::base())
        .child(text)
}

/// Anchored dropdown container for an expanded inline header menu group.
pub fn header_menu_dropdown() -> Div {
    div()
        .min_w(px(190.))
        .p_1()
        .rounded(Shape::lg())
        .bg(color(Role::Panel))
        .border_1()
        .border_color(color(Role::Border).opacity(0.55))
        .shadow_md()
        .flex()
        .flex_col()
        .gap(px(2.))
}

/// Concise menu row displaying a setting label, its current value, and a trailing
/// chevron indicating further choices can be cycled or opened.
pub fn menu_value_row(
    id: &'static str,
    label: impl Into<SharedString>,
    value: impl Into<SharedString>,
    availability: crate::ActionAvailability,
    on_activate: impl Fn(&gpui::ClickEvent, &mut Window, &mut gpui::App) + 'static,
) -> Stateful<Div> {
    let label: SharedString = label.into();
    let value: SharedString = value.into();
    let aria = format!("{label}: {value}");
    let enabled = availability.can_activate();
    let mut row_el = div()
        .id(id)
        .role(gpui::Role::Button)
        .aria_label(aria)
        .w_full()
        .px_2()
        .py(px(5.))
        .rounded(Shape::sm())
        .border_1()
        .border_color(color(Role::Border).opacity(0.0))
        .flex()
        .items_center()
        .justify_between()
        .gap_2()
        .text_size(TypeScale::base())
        .child(
            div()
                .text_color(color(if enabled { Role::Body } else { Role::Disabled }))
                .child(label),
        )
        .child(
            row()
                .gap_1()
                .flex_none()
                .child(
                    div()
                        .text_size(TypeScale::sm())
                        .text_color(color(if enabled { Role::Muted } else { Role::Disabled }))
                        .child(value),
                )
                .child(crate::icon_view(
                    crate::Icon::ChevronRight,
                    15.,
                    if enabled { Role::Muted } else { Role::Disabled },
                )),
        );
    if enabled {
        row_el = row_el
            .tab_index(0)
            .cursor_pointer()
            .focus_visible(|d| d.border_2().border_color(color(Role::Accent)))
            .hover(|d| d.bg(color(Role::Hover)))
            .on_click(on_activate);
    } else {
        row_el = row_el
            .cursor(CursorStyle::Arrow)
            .a11y_synthetic_children(|builder| builder.parent_node().set_disabled());
    }
    row_el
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
