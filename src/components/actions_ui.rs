//! Action controls: presentation modes, standalone switches, segmented controls, and toolbars.

use crate::{
    appearance::{
        BorderRole, ButtonVariant, InteractionState, Shape, Space, TextRole, apply_state,
        apply_text, border_style, color,
    },
    components::controls::{pill, segmented_track},
    primitives::focus::focus_ring,
};
use bd_theme::Role;
use gpui::{
    App, Div, ElementId, InteractiveElement, ParentElement, SharedString, Stateful,
    StatefulInteractiveElement, Styled, Toggled, Window, div, prelude::*, px,
};
use std::rc::Rc;

/// Shared presentation density for components that adapt between compact toolbars/minis
/// and detailed workspaces while retaining their identity and behavior.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum PresentationMode {
    /// Tighter footprint for inline toolbars, minis, and narrow regions.
    Compact,
    /// Full labels and generous breathing room for primary sheets and inspectors.
    #[default]
    Detailed,
}

/// Standalone accessible boolean switch (without a full-width settings row wrapper).
pub fn switch_control(
    id: impl Into<ElementId>,
    label: impl Into<SharedString>,
    checked: bool,
    on_toggle: impl Fn(bool, &mut Window, &mut App) + 'static,
) -> Stateful<Div> {
    let label: SharedString = label.into();
    focus_ring(
        div()
            .id(id)
            .role(gpui::Role::Switch)
            .aria_label(label)
            .aria_toggled(if checked {
                Toggled::True
            } else {
                Toggled::False
            })
            .tab_index(0)
            .cursor_pointer()
            .flex_none()
            .w(px(34.))
            .h(px(20.))
            .rounded(Shape::full())
            .p(px(2.))
            .flex()
            .items_center()
            .border_1()
            .border_color(color(if checked { Role::Accent } else { Role::Border }))
            .when(checked, |d| d.bg(color(Role::Focus)).justify_end())
            .when(!checked, |d| d.bg(color(Role::Raised)).justify_start())
            .on_click(move |_, window, cx| on_toggle(!checked, window, cx))
            .child(
                div()
                    .size(px(14.))
                    .rounded(Shape::full())
                    .bg(color(if checked { Role::Accent } else { Role::Muted })),
            ),
    )
}

/// Mutually exclusive segmented control built on [`segmented_track`] and [`pill`].
pub fn segmented_control(
    id_prefix: &'static str,
    options: &[&'static str],
    selected: usize,
    mode: PresentationMode,
    on_select: impl Fn(usize, &mut Window, &mut App) + 'static,
) -> Div {
    let cb = Rc::new(on_select);
    segmented_track().children(options.iter().enumerate().map(|(index, label)| {
        let cb = cb.clone();
        let active = index == selected;
        if mode == PresentationMode::Compact {
            apply_state(
                div(),
                ButtonVariant::Ghost,
                if active {
                    InteractionState::selected()
                } else {
                    InteractionState::resting()
                },
            )
            .id((id_prefix, index))
            .role(gpui::Role::Button)
            .aria_label(*label)
            .aria_selected(active)
            .tab_index(0)
            .px(Space::SM)
            .py(Space::XXS)
            .rounded(Shape::sm())
            .on_click(move |_, w, cx| cb(index, w, cx))
            .child(apply_text(div(), TextRole::Meta).child(*label))
        } else {
            pill((id_prefix, index), label, active).on_click(move |_, w, cx| cb(index, w, cx))
        }
    }))
}

/// Quiet horizontal toolbar grouping related actions without heavy chrome.
pub fn toolbar(mode: PresentationMode) -> Div {
    let (gap, pad_x, pad_y) = match mode {
        PresentationMode::Compact => (Space::XS, Space::XS, Space::XXS),
        PresentationMode::Detailed => (Space::SM, Space::SM, Space::XS),
    };
    div()
        .flex()
        .items_center()
        .gap(gap)
        .px(pad_x)
        .py(pad_y)
        .rounded(Shape::md())
}

/// Restrained `1px` vertical separator between toolbar action groups.
pub fn toolbar_divider() -> Div {
    div()
        .w(px(1.))
        .h(px(18.))
        .mx(Space::XXS)
        .bg(border_style(BorderRole::Hairline).color)
}
