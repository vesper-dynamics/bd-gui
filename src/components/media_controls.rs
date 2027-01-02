//! Shared content-first media chrome. No playback logic or file access.
use crate::{Icon, Role, color, row};
use gpui::{
    App, ClickEvent, Context, Div, ElementId, Render, Stateful, Window, div, prelude::*, px,
};

/// A small solid floating capsule for related media controls.
pub fn media_island() -> Div {
    row()
        .occlude()
        .flex_none()
        .items_center()
        .gap_1()
        .px_2()
        .py_1()
        .rounded_full()
        .bg(color(Role::Panel))
        .border_1()
        .border_color(color(Role::Border))
}

struct MediaHint(&'static str);
impl Render for MediaHint {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        div()
            .px_2()
            .py_1()
            .rounded_md()
            .bg(color(Role::Raised))
            .text_color(color(Role::Body))
            .text_size(px(12.))
            .child(self.0)
    }
}

/// A familiar icon with visible focus, disabled semantics, and an explicit action.
/// The primary transport receives a larger accent-filled circular target.
pub fn transport_button(
    id: impl Into<ElementId>,
    icon: Icon,
    label: &'static str,
    primary: bool,
    enabled: bool,
    action: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
) -> Stateful<Div> {
    let size = if primary { 40. } else { 32. };
    div()
        .id(id)
        .role(gpui::Role::Button)
        .aria_label(label)
        .tooltip(move |_, cx| cx.new(|_| MediaHint(label)).into())
        .w(px(size))
        .h(px(size))
        .rounded_full()
        .flex_none()
        .flex()
        .items_center()
        .justify_center()
        .when(primary && enabled, |d| d.bg(color(Role::Accent)))
        .when(enabled, |d| {
            d.tab_index(0)
                .cursor_pointer()
                .hover(|d| {
                    d.bg(if primary {
                        color(Role::Accent).opacity(0.85)
                    } else {
                        color(Role::Hover)
                    })
                })
                .focus_visible(|d| d.border_2().border_color(color(Role::Body)))
                .on_click(action)
        })
        .when(!enabled, |d| {
            d.a11y_synthetic_children(|b| b.parent_node().set_disabled())
        })
        .child(
            gpui::svg()
                .path(icon.asset_path())
                .size(px(if primary { 26. } else { 19. }))
                .flex_none()
                .text_color(if !enabled {
                    color(Role::Disabled)
                } else if primary {
                    crate::canvas_bg()
                } else {
                    color(Role::Body)
                }),
        )
}
