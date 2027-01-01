//! Reusable interactive controls, badges, toggles, keycaps, and cards.
use crate::theme::{Shape, TypeScale, canvas_bg, color};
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
    div().flex().items_center().gap_2()
}

/// Vertical stack with standard `8px` spacing.
pub fn col() -> Div {
    div().flex().flex_col().gap_2()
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
    div()
        .id(id)
        .role(gpui::Role::Button)
        .aria_label(aria)
        .tab_index(0)
        .focus_visible(|d| d.border_2().border_color(color(Role::Accent)))
        .flex_none()
        .px_3()
        .py_1()
        .rounded(Shape::md())
        .border_1()
        .border_color(color(Role::Border).opacity(0.0))
        .cursor_pointer()
        .text_size(TypeScale::base())
        .line_height(crate::scale_font(px(20.)))
        .when(variant == ButtonVariant::Primary, |d| {
            d.bg(color(Role::Focus))
                .text_color(color(Role::Accent))
                .border_color(color(Role::Accent).opacity(0.45))
        })
        .when(variant == ButtonVariant::Secondary, |d| {
            d.bg(color(Role::Raised))
                .text_color(color(Role::Body))
                .border_color(color(Role::Border).opacity(0.32))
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
        .child(text)
}

/// Focus-switcher segment control for switching primary workspace representations.
pub fn pill(id: &'static str, label: &'static str, selected: bool) -> Stateful<Div> {
    div()
        .id(id)
        .role(gpui::Role::Button)
        .aria_label(label)
        .aria_selected(selected)
        .tab_index(0)
        .focus_visible(|d| d.border_2().border_color(color(Role::Accent)))
        .flex_none()
        .px_3()
        .py(px(3.))
        .rounded(Shape::md())
        .border_1()
        .border_color(color(Role::Border).opacity(0.0))
        .cursor_pointer()
        .text_size(crate::scale_font(px(12.5)))
        .line_height(crate::scale_font(px(18.)))
        .when(selected, |style| {
            style
                .bg(color(Role::Focus))
                .border_color(color(Role::Accent).opacity(0.45))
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
        .border_color(color(Role::Border).opacity(0.45))
}

struct Hint(&'static str);
impl Render for Hint {
    fn render(&mut self, _: &mut gpui::Window, _: &mut Context<Self>) -> impl IntoElement {
        div()
            .rounded_lg()
            .border_1()
            .border_color(color(Role::Border).opacity(0.45))
            .bg(color(Role::Raised))
            .px_2()
            .py_1()
            .shadow_md()
            .text_size(TypeScale::sm())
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
        .tab_index(0)
        .focus_visible(|d| d.border_2().border_color(color(Role::Accent)))
        .tooltip(move |_, cx| cx.new(|_| Hint(hint)).into())
        .flex_none()
        .flex()
        .justify_center()
        .items_center()
        .rounded(Shape::md())
        .border_1()
        .border_color(color(Role::Border).opacity(0.0))
        .w(px(32.))
        .h(px(30.))
        .cursor_pointer()
        .when(selected, |d| {
            d.bg(color(Role::Focus))
                .border_color(color(Role::Accent).opacity(0.45))
        })
        .hover(|d| d.bg(color(Role::Hover)))
        .child(icon)
}

/// Quiet hairline-bordered card container for peripheral and detail regions.
pub fn card() -> Div {
    div()
        .rounded(Shape::lg())
        .border_1()
        .border_color(color(Role::Border).opacity(0.45))
        .bg(color(Role::Panel))
}

/// Subtle section label for settings and peripheral groups.
pub fn section_label(label: impl Into<SharedString>) -> Div {
    div()
        .text_size(TypeScale::sm())
        .text_color(color(Role::Muted))
        .child(label.into())
}

/// Compact rounded metadata badge.
pub fn badge(label: impl Into<SharedString>, emphasized: bool) -> Div {
    div()
        .flex_none()
        .px_2()
        .py(px(2.))
        .rounded_lg()
        .text_size(TypeScale::xs())
        .line_height(crate::scale_font(px(15.)))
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
    div()
        .flex_none()
        .px_2()
        .py(px(2.))
        .rounded_lg()
        .bg(color(Role::Raised))
        .text_size(TypeScale::xs())
        .line_height(crate::scale_font(px(15.)))
        .text_color(color(role))
        .child(label.into())
}

/// Compact keyboard shortcut keycap (e.g. `Ctrl+L`, `Esc`).
pub fn kbd(shortcut: impl Into<SharedString>) -> Div {
    div()
        .flex_none()
        .px(px(5.))
        .py(px(1.))
        .rounded_sm()
        .border_1()
        .border_color(color(Role::Border).opacity(0.45))
        .bg(canvas_bg())
        .font_family("Noto Sans Mono")
        .text_size(TypeScale::xs())
        .text_color(color(Role::Muted))
        .child(shortcut.into())
}

/// Clickable list item surface with consistent selection and hover states.
pub fn list_row(id: impl Into<gpui::ElementId>, selected: bool) -> Stateful<Div> {
    div()
        .id(id)
        .role(gpui::Role::Button)
        .aria_selected(selected)
        .tab_index(0)
        .focus_visible(|d| d.border_2().border_color(color(Role::Accent)))
        .cursor_pointer()
        .rounded(Shape::sm())
        .border_1()
        .border_color(color(Role::Border).opacity(0.0))
        .px_2()
        .py(px(4.))
        .when(selected, |d| {
            d.bg(color(Role::Focus))
                .border_color(color(Role::Accent).opacity(0.45))
        })
        .when(!selected, |d| d.hover(|h| h.bg(color(Role::Hover))))
}

/// Interactive boolean switch row with pill indicator.
pub fn toggle_row(
    id: &'static str,
    label: impl Into<SharedString>,
    enabled: bool,
) -> Stateful<Div> {
    let text: SharedString = label.into();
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
        .focus_visible(|d| d.border_2().border_color(color(Role::Accent)))
        .cursor_pointer()
        .rounded(Shape::sm())
        .border_1()
        .border_color(color(Role::Border).opacity(0.0))
        .px_2()
        .py(px(5.))
        .hover(|d| d.bg(color(Role::Hover)))
        .flex()
        .items_center()
        .justify_between()
        .child(
            div()
                .text_size(TypeScale::base())
                .text_color(color(Role::Body))
                .child(text),
        )
        .child(
            div()
                .flex_none()
                .w(px(32.))
                .h(px(18.))
                .rounded_full()
                .p(px(2.))
                .flex()
                .items_center()
                .when(enabled, |d| d.bg(color(Role::Focus)).justify_end())
                .when(!enabled, |d| d.bg(color(Role::Raised)).justify_start())
                .border_1()
                .border_color(color(if enabled { Role::Accent } else { Role::Border }))
                .child(div().size(px(12.)).rounded_full().bg(color(if enabled {
                    Role::Accent
                } else {
                    Role::Muted
                }))),
        )
}

/// Clickable selector button displaying a label and current value with chevron.
pub fn select_button(
    id: &'static str,
    label: &'static str,
    value: impl Into<SharedString>,
) -> Stateful<Div> {
    let value: SharedString = value.into();
    div()
        .id(id)
        .role(gpui::Role::Button)
        .aria_label(format!("Change {label}"))
        .aria_value(value.clone())
        .tab_index(0)
        .focus_visible(|d| d.border_2().border_color(color(Role::Accent)))
        .cursor_pointer()
        .rounded(Shape::md())
        .border_1()
        .border_color(color(Role::Border).opacity(0.45))
        .bg(color(Role::Raised))
        .px_3()
        .py_2()
        .hover(|d| d.bg(color(Role::Hover)))
        .flex()
        .items_center()
        .justify_between()
        .child(
            div()
                .text_size(TypeScale::base())
                .text_color(color(Role::Body))
                .truncate()
                .child(value),
        )
        .child(
            div()
                .text_size(TypeScale::xs())
                .text_color(color(Role::Muted))
                .child("▾"),
        )
}

/// Inline status banner for notices, warnings, or errors.
pub fn banner(message: impl Into<SharedString>, role: Role) -> Div {
    div()
        .rounded_lg()
        .border_1()
        .border_color(color(Role::Border).opacity(0.45))
        .bg(color(Role::Raised))
        .px_3()
        .py_2()
        .text_size(TypeScale::sm())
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
        .rounded_full()
        .bg(canvas_bg())
        .border_1()
        .border_color(color(Role::Border).opacity(0.45))
        .overflow_hidden()
        .child(
            div()
                .h_full()
                .w(gpui::relative(pct))
                .rounded_full()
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
