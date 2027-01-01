//! Modal dialog backdrop and framed overlay cards.
use crate::{
    controls::card,
    theme::{TypeScale, color},
};
use bd_theme::Role;
use gpui::{Div, SharedString, div, prelude::*, px, rgba};

/// Full-window translucent scrim that occludes underlying pointer events.
/// This is presentation, not a modal keyboard/focus barrier. The host must
/// gate or remove underlying actions and route focus until explicitly dismissed.
pub fn modal_backdrop() -> Div {
    div()
        .absolute()
        .inset_0()
        .occlude()
        .bg(rgba(0x0b090ecc))
        .flex()
        .items_center()
        .justify_center()
        .p_6()
}

/// Framed modal dialog surface with title header and bounded width.
pub fn modal_card(title: impl Into<SharedString>, max_width_px: f32) -> Div {
    card()
        .w_full()
        .max_w(px(max_width_px))
        .shadow_lg()
        .p_5()
        .flex()
        .flex_col()
        .gap_4()
        .child(
            div()
                .pb_2()
                .border_b_1()
                .border_color(color(Role::Border))
                .text_size(TypeScale::md())
                .text_color(color(Role::Body))
                .child(title.into()),
        )
}
