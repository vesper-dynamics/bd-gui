//! Reusable interactive controls, badges, toggles, keycaps, and cards.
use crate::{
    appearance::{
        BorderRole, Elevation, Shape, Space, SurfaceRole, TextRole, apply_elevation, apply_surface,
        apply_text, border_style, canvas_bg, color,
    },
    primitives::focus::focus_ring,
};
use bd_theme::Role;
use gpui::{Context, Div, Render, SharedString, Stateful, div, prelude::*, px};

/// Visual prominence variant for [`button_variant`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ButtonVariant {
    /// Highlighted primary action (accent focus fill).
    Primary,
    /// Subtle raised surface button.
    Secondary,
    /// Transparent ghost button that lifts on hover.
    Ghost,
    /// Destructive action button tinted with error ink.
    Danger,
}

/// Horizontal control group with standard `8px` spacing.
pub fn row() -> Div {
    div().flex().items_center().gap(Space::SM)
}

/// Vertical stack with standard `8px` spacing.
pub fn col() -> Div {
    div().flex().flex_col().gap(Space::SM)
}

/// Labeled action surface. Hosts attach listeners and keyboard actions.
pub fn button(id: &'static str, label: &'static str, selected: bool) -> Stateful<Div> {
    button_variant(
        id,
        label,
        if selected {
            ButtonVariant::Primary
        } else {
            ButtonVariant::Ghost
        },
    )
}

/// Labeled action button with explicit [`ButtonVariant`] styling.
pub fn button_variant(
    id: &'static str,
    label: impl Into<SharedString>,
    variant: ButtonVariant,
) -> Stateful<Div> {
    let text: SharedString = label.into();
    let aria = text.clone();
    focus_ring(
        apply_text(div(), TextRole::Body)
            .id(id)
            .role(gpui::Role::Button)
            .aria_label(aria)
            .tab_index(0)
            .flex_none()
            .px(Space::MD)
            .py(Space::XS)
            .rounded(Shape::md())
            .border_1()
            .border_color(border_style(BorderRole::None).color)
            .cursor_pointer()
            .when(variant == ButtonVariant::Primary, |d| {
                d.bg(color(Role::Focus))
                    .text_color(color(Role::Accent))
                    .border_color(border_style(BorderRole::Emphasis).color)
            })
            .when(variant == ButtonVariant::Secondary, |d| {
                d.bg(color(Role::Raised))
                    .text_color(color(Role::Body))
                    .border_color(border_style(BorderRole::Hairline).color)
            })
            .when(variant == ButtonVariant::Ghost, |d| {
                d.text_color(color(Role::Body))
            })
            .when(variant == ButtonVariant::Danger, |d| {
                d.bg(color(Role::Raised))
                    .text_color(color(Role::Error))
                    .border_color(color(Role::Error))
            })
            .hover(|d| d.bg(color(Role::Hover)).text_color(color(Role::Body)))
            .child(text),
    )
}

/// Focus-switcher segment control for switching primary workspace representations.
pub fn pill(id: &'static str, label: &'static str, selected: bool) -> Stateful<Div> {
    focus_ring(
        apply_text(div(), TextRole::Label)
            .id(id)
            .role(gpui::Role::Button)
            .aria_label(label)
            .aria_selected(selected)
            .tab_index(0)
            .flex_none()
            .px(Space::MD)
            .py(Space::XXS)
            .rounded(Shape::md())
            .border_1()
            .border_color(border_style(BorderRole::None).color)
            .cursor_pointer()
            .when(selected, |style| {
                apply_elevation(
                    style
                        .bg(color(Role::Focus))
                        .border_color(border_style(BorderRole::Emphasis).color)
                        .text_color(color(Role::Body)),
                    Elevation::Subtle,
                )
            })
            .when(!selected, |style| {
                style
                    .text_color(color(Role::Muted))
                    .hover(|h| h.bg(color(Role::Hover)).text_color(color(Role::Body)))
            })
            .child(label),
    )
}

/// Recessed segmented-control track holding mutually exclusive focus pills.
pub fn segmented_track() -> Div {
    div()
        .flex()
        .items_center()
        .gap(Space::XXS)
        .p(Space::XXS)
        .rounded(Shape::lg())
        .bg(canvas_bg())
        .border_1()
        .border_color(border_style(BorderRole::Hairline).color)
}

struct Hint(&'static str);
impl Render for Hint {
    fn render(&mut self, _: &mut gpui::Window, _: &mut Context<Self>) -> impl IntoElement {
        apply_elevation(
            apply_text(
                apply_surface(div(), SurfaceRole::Overlay)
                    .rounded(Shape::md())
                    .px(Space::SM)
                    .py(Space::XS),
                TextRole::Label,
            ),
            Elevation::Overlay,
        )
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
    focus_ring(
        div()
            .id(id)
            .role(gpui::Role::Button)
            .aria_label(hint)
            .aria_selected(selected)
            .tab_index(0)
            .tooltip(move |_, cx| cx.new(|_| Hint(hint)).into())
            .flex_none()
            .flex()
            .justify_center()
            .items_center()
            .rounded(Shape::md())
            .border_1()
            .border_color(border_style(BorderRole::None).color)
            .w(px(32.))
            .h(px(30.))
            .cursor_pointer()
            .when(selected, |d| {
                d.bg(color(Role::Focus))
                    .border_color(border_style(BorderRole::Emphasis).color)
            })
            .hover(|d| d.bg(color(Role::Hover)))
            .child(icon),
    )
}

/// Quiet hairline-bordered card container for peripheral and detail regions.
pub fn card() -> Div {
    apply_surface(div(), SurfaceRole::Content).rounded(Shape::lg())
}

/// Subtle section label for settings and peripheral groups.
pub fn section_label(label: impl Into<SharedString>) -> Div {
    apply_text(div(), TextRole::Meta).child(label.into())
}

/// Compact rounded metadata badge.
pub fn badge(label: impl Into<SharedString>, emphasized: bool) -> Div {
    apply_text(div(), TextRole::Meta)
        .flex_none()
        .px(Space::SM)
        .py(Space::XXS)
        .rounded(Shape::lg())
        .when(emphasized, |d| {
            d.bg(color(Role::Focus)).text_color(color(Role::Accent))
        })
        .when(!emphasized, |d| {
            d.bg(color(Role::Raised)).text_color(color(Role::Muted))
        })
        .child(label.into())
}

/// Semantic-colored status badge (e.g. `+12` success, `-4` error, `M` alert).
pub fn status_badge(label: impl Into<SharedString>, role: Role) -> Div {
    apply_text(div(), TextRole::Meta)
        .flex_none()
        .px(Space::SM)
        .py(Space::XXS)
        .rounded(Shape::lg())
        .bg(color(Role::Raised))
        .text_color(color(role))
        .child(label.into())
}

/// Compact keyboard shortcut keycap (e.g. `Ctrl+L`, `Esc`).
pub fn kbd(shortcut: impl Into<SharedString>) -> Div {
    apply_text(div(), TextRole::Code)
        .flex_none()
        .px(Space::XS)
        .py(px(1.))
        .rounded(Shape::xs())
        .border_1()
        .border_color(border_style(BorderRole::Hairline).color)
        .bg(canvas_bg())
        .text_color(color(Role::Muted))
        .child(shortcut.into())
}

/// Clickable list item surface with consistent selection and hover states.
pub fn list_row(id: impl Into<gpui::ElementId>, selected: bool) -> Stateful<Div> {
    focus_ring(
        div()
            .id(id)
            .role(gpui::Role::Button)
            .aria_selected(selected)
            .tab_index(0)
            .cursor_pointer()
            .rounded(Shape::sm())
            .border_1()
            .border_color(border_style(BorderRole::None).color)
            .px(Space::SM)
            .py(Space::XS)
            .when(selected, |d| {
                d.bg(color(Role::Focus))
                    .border_color(border_style(BorderRole::Emphasis).color)
            })
            .when(!selected, |d| d.hover(|h| h.bg(color(Role::Hover)))),
    )
}

/// Interactive boolean switch row with pill indicator.
pub fn toggle_row(
    id: &'static str,
    label: impl Into<SharedString>,
    enabled: bool,
) -> Stateful<Div> {
    let text: SharedString = label.into();
    focus_ring(
        div()
            .id(id)
            .role(gpui::Role::Switch)
            .aria_label(text.clone())
            .aria_toggled(if enabled {
                gpui::Toggled::True
            } else {
                gpui::Toggled::False
            })
            .tab_index(0)
            .cursor_pointer()
            .rounded(Shape::sm())
            .border_1()
            .border_color(border_style(BorderRole::None).color)
            .px(Space::SM)
            .py(Space::XS)
            .hover(|d| d.bg(color(Role::Hover)))
            .flex()
            .items_center()
            .justify_between()
            .child(apply_text(div(), TextRole::Body).child(text))
            .child(
                div()
                    .flex_none()
                    .w(px(32.))
                    .h(px(18.))
                    .rounded(Shape::full())
                    .p(Space::XXS)
                    .flex()
                    .items_center()
                    .when(enabled, |d| d.bg(color(Role::Focus)).justify_end())
                    .when(!enabled, |d| d.bg(color(Role::Raised)).justify_start())
                    .border_1()
                    .border_color(color(if enabled { Role::Accent } else { Role::Border }))
                    .child(
                        div()
                            .size(px(12.))
                            .rounded(Shape::full())
                            .bg(color(if enabled { Role::Accent } else { Role::Muted })),
                    ),
            ),
    )
}

/// Clickable selector button displaying a label and current value with chevron.
pub fn select_button(
    id: &'static str,
    label: &'static str,
    value: impl Into<SharedString>,
) -> Stateful<Div> {
    let value: SharedString = value.into();
    focus_ring(
        apply_surface(div().id(id), SurfaceRole::Raised)
            .role(gpui::Role::Button)
            .aria_label(format!("Change {label}"))
            .aria_value(value.clone())
            .tab_index(0)
            .cursor_pointer()
            .rounded(Shape::md())
            .px(Space::MD)
            .py(Space::SM)
            .hover(|d| d.bg(color(Role::Hover)))
            .flex()
            .items_center()
            .justify_between()
            .child(apply_text(div(), TextRole::Body).truncate().child(value))
            .child(apply_text(div(), TextRole::Meta).child("▾")),
    )
}

/// Inline status banner for notices, warnings, or errors.
pub fn banner(message: impl Into<SharedString>, role: Role) -> Div {
    apply_text(
        apply_surface(div(), SurfaceRole::Raised)
            .rounded(Shape::lg())
            .px(Space::MD)
            .py(Space::SM),
        TextRole::Label,
    )
    .text_color(color(role))
    .child(message.into())
}

/// Normalize progress, keeping non-finite measurements indeterminate at zero.
pub fn progress_fraction(fraction: f32) -> f32 {
    if fraction.is_finite() {
        fraction.clamp(0., 1.)
    } else {
        0.
    }
}

/// Horizontal progress bar clamped to `0.0..=1.0`.
pub fn progress_bar(fraction: f32, role: Role) -> Div {
    let pct = progress_fraction(fraction);
    div()
        .w_full()
        .h(px(6.))
        .rounded(Shape::full())
        .bg(canvas_bg())
        .border_1()
        .border_color(border_style(BorderRole::Hairline).color)
        .overflow_hidden()
        .child(
            div()
                .h_full()
                .w(gpui::relative(pct))
                .rounded(Shape::full())
                .bg(color(role)),
        )
}

/// Named progress indicator exposing its numeric value to assistive technology.
/// The host supplies the measurement; this component does not start any work.
pub fn labelled_progress(
    id: &'static str,
    label: impl Into<SharedString>,
    fraction: f32,
    role: Role,
) -> Stateful<Div> {
    let fraction = progress_fraction(fraction);
    div()
        .id(id)
        .role(gpui::Role::ProgressIndicator)
        .aria_label(label)
        .aria_min_numeric_value(0.)
        .aria_max_numeric_value(1.)
        .aria_numeric_value(f64::from(fraction))
        .w_full()
        .child(progress_bar(fraction, role))
}
