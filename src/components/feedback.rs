//! Feedback components: status indicators, tooltips, alert banners, and confirmation dialogs.

use crate::{
    appearance::{
        BorderRole, ButtonVariant, Elevation, InteractionState, Shape, Space, SurfaceRole,
        TextRole, apply_elevation, apply_state, apply_surface, apply_text, border_style, color,
    },
    components::{actions_ui::PresentationMode, icons::Icon},
    primitives::{
        drawing::icon_glyph,
        focus::focus_ring,
        layout::{col, row, spacer},
    },
};
use bd_theme::Role;
use gpui::{App, Div, SharedString, Window, div, prelude::*, px};

/// Semantic status indicator pairing a color dot with readable text (never color alone).
pub fn status_indicator(
    label: impl Into<SharedString>,
    detail: Option<SharedString>,
    role: Role,
    mode: PresentationMode,
) -> Div {
    let label: SharedString = label.into();
    let base = row()
        .gap(Space::XS)
        .px(Space::SM)
        .py(Space::XXS)
        .rounded(Shape::full())
        .bg(color(Role::Raised))
        .child(div().size(px(8.)).rounded(Shape::full()).bg(color(role)))
        .child(
            apply_text(div(), TextRole::Meta)
                .text_color(color(role))
                .child(label),
        );
    match (mode, detail) {
        (PresentationMode::Detailed, Some(detail)) => {
            base.child(apply_text(div(), TextRole::Meta).child(format!("· {detail}")))
        }
        _ => base,
    }
}

/// Shared floating tooltip surface styled with `SurfaceRole::Overlay` and `Elevation::Floating`.
pub fn tooltip_card(text: impl Into<SharedString>) -> Div {
    apply_elevation(
        apply_surface(div(), SurfaceRole::Overlay)
            .px(Space::SM)
            .py(Space::XS)
            .rounded(Shape::sm())
            .child(apply_text(div(), TextRole::Meta).child(text.into())),
        Elevation::Floating,
    )
}

/// Structured inline alert banner with semantic icon, title, detail, and optional action.
pub fn alert_banner(
    title: impl Into<SharedString>,
    detail: impl Into<SharedString>,
    role: Role,
    action_label: Option<&'static str>,
    on_action: Option<impl Fn(&mut Window, &mut App) + 'static>,
) -> Div {
    let icon = match role {
        Role::Success => Icon::Check,
        Role::Error | Role::Diagnostic => Icon::Close,
        Role::Alert => Icon::Bell,
        _ => Icon::Review,
    };
    apply_surface(div(), SurfaceRole::Raised)
        .p(Space::MD)
        .rounded(Shape::md())
        .border_1()
        .border_color(color(role).opacity(0.45))
        .flex()
        .items_center()
        .gap(Space::MD)
        .child(icon_glyph(icon, px(18.), color(role)))
        .child(
            col()
                .gap(Space::XXS)
                .flex_1()
                .min_w(px(0.))
                .child(
                    apply_text(div(), TextRole::Label)
                        .text_color(color(role))
                        .child(title.into()),
                )
                .child(apply_text(div(), TextRole::Meta).child(detail.into())),
        )
        .when_some(action_label.zip(on_action), |d, (label, cb)| {
            d.child(focus_ring(
                apply_state(div(), ButtonVariant::Secondary, InteractionState::resting())
                    .id("alert-action")
                    .tab_index(0)
                    .px(Space::MD)
                    .py(Space::XS)
                    .rounded(Shape::sm())
                    .on_click(move |_, w, cx| cb(w, cx))
                    .child(label),
            ))
        })
}

/// Standard confirmation dialog body meant to sit inside `ModalScope::dialog(...)`.
pub fn confirm_dialog(
    message: impl Into<SharedString>,
    confirm_label: impl Into<SharedString>,
    confirm_tone: ButtonVariant,
    on_cancel: impl Fn(&mut Window, &mut App) + 'static,
    on_confirm: impl Fn(&mut Window, &mut App) + 'static,
) -> Div {
    col()
        .gap(Space::LG)
        .child(apply_text(div(), TextRole::Body).child(message.into()))
        .child(
            row()
                .gap(Space::SM)
                .pt(Space::SM)
                .border_t_1()
                .border_color(border_style(BorderRole::Hairline).color)
                .child(spacer())
                .child(focus_ring(
                    apply_state(div(), ButtonVariant::Ghost, InteractionState::resting())
                        .id("dialog-cancel")
                        .tab_index(0)
                        .px(Space::MD)
                        .py(Space::XS)
                        .rounded(Shape::md())
                        .on_click(move |_, w, cx| on_cancel(w, cx))
                        .child("Cancel"),
                ))
                .child(focus_ring(
                    apply_state(div(), confirm_tone, InteractionState::resting())
                        .id("dialog-confirm")
                        .tab_index(0)
                        .px(Space::MD)
                        .py(Space::XS)
                        .rounded(Shape::md())
                        .on_click(move |_, w, cx| on_confirm(w, cx))
                        .child(confirm_label.into()),
                )),
        )
}
