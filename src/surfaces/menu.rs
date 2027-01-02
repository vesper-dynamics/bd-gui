//! Popup menus: context menus at the pointer and choices opened from a control.
//!
//! Entries are data and selection is an intent. The host performs the action and
//! rechecks its availability.

use crate::{
    appearance::{BorderRole, Shape, Space, TextRole, apply_text, border_style, color},
    components::{
        controls::select_button,
        icons::{Icon, icon_view},
    },
    surfaces::popover::{AnchoredPopover, PopoverPlacement},
};
use bd_theme::Role;
use gpui::{
    App, Deferred, Div, ElementId, KeyDownEvent, Pixels, Point, SharedString, Window, div,
    prelude::*, px,
};
use std::{cell::Cell, rc::Rc};

/// One action or choice in a [`PopupMenu`].
#[derive(Debug, Clone, Default)]
pub struct MenuItem {
    label: SharedString,
    icon: Option<Icon>,
    shortcut: Option<SharedString>,
    checked: Option<bool>,
    destructive: bool,
    disabled: bool,
}

impl MenuItem {
    /// Start an available action named `label`.
    pub fn new(label: impl Into<SharedString>) -> Self {
        Self {
            label: label.into(),
            ..Self::default()
        }
    }

    /// Leading symbol.
    pub fn icon(mut self, icon: Icon) -> Self {
        self.icon = Some(icon);
        self
    }

    /// Trailing shortcut hint. The host owns the binding itself.
    pub fn shortcut(mut self, shortcut: impl Into<SharedString>) -> Self {
        self.shortcut = Some(shortcut.into());
        self
    }

    /// Show this entry as a choice that is on or off.
    pub fn checked(mut self, checked: bool) -> Self {
        self.checked = Some(checked);
        self
    }

    /// Mark a destructive action.
    pub fn destructive(mut self) -> Self {
        self.destructive = true;
        self
    }

    /// Show the action but skip it for pointer and keyboard activation.
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }
}

/// An entry of a [`PopupMenu`]. Separators count toward entry indices.
#[derive(Debug, Clone)]
pub enum MenuEntry {
    /// An action or choice.
    Item(MenuItem),
    /// A quiet rule between groups.
    Separator,
}

impl From<MenuItem> for MenuEntry {
    fn from(item: MenuItem) -> Self {
        Self::Item(item)
    }
}

impl MenuEntry {
    const fn selectable(&self) -> bool {
        matches!(self, Self::Item(item) if !item.disabled)
    }
}

/// Keyboard-navigable menu attached to a trigger or opened at the pointer.
///
/// Arrow keys, Home and End move the highlight, Enter or Space selects, and
/// Escape, Tab or an outside click dismisses. Hosts call [`PopupMenu::close`]
/// when handling either callback.
pub struct PopupMenu {
    popover: AnchoredPopover,
    highlighted: Rc<Cell<Option<usize>>>,
}

impl PopupMenu {
    /// Create a dismissed menu of logical `width`.
    pub fn new(placement: PopoverPlacement, width: f32, cx: &mut App) -> Self {
        Self {
            popover: AnchoredPopover::new(placement, width, cx),
            highlighted: Rc::default(),
        }
    }

    /// Wrap the control that opens this menu so the menu stays attached to it.
    pub fn trigger(&self, trigger: impl IntoElement) -> Div {
        self.popover.trigger(trigger)
    }

    /// Whether the menu is currently open.
    pub fn is_open(&self) -> bool {
        self.popover.is_open()
    }

    /// Open from the tracked trigger with an optional entry already highlighted.
    pub fn open(&mut self, highlighted: Option<usize>, window: &mut Window, cx: &mut App) {
        self.highlighted.set(highlighted);
        self.popover.open(window, cx);
    }

    /// Open at a window position, usually a right click's `event.position`.
    pub fn open_at_pointer(&mut self, position: Point<Pixels>, window: &mut Window, cx: &mut App) {
        self.highlighted.set(None);
        self.popover.open_at_pointer(position, window, cx);
    }

    /// Close and restore prior focus.
    pub fn close(&mut self, window: &mut Window, cx: &mut App) {
        self.popover.close(window, cx);
    }

    /// Render the menu while visible. `on_select` receives the entry index.
    pub fn render(
        &self,
        window: &mut Window,
        entries: &[MenuEntry],
        on_select: impl Fn(usize, &mut Window, &mut App) + 'static,
        on_dismiss: impl Fn(&mut Window, &mut App) + 'static,
    ) -> Option<Deferred> {
        let select: Select = Rc::new(on_select);
        let dismiss = Rc::new(on_dismiss);
        let selectable: Rc<[bool]> = entries.iter().map(MenuEntry::selectable).collect();
        // One leading column for the whole menu keeps labels aligned.
        let leads = entries.iter().any(|entry| {
            matches!(entry, MenuEntry::Item(item) if item.checked.is_some() || item.icon.is_some())
        });
        let rows: Vec<_> = entries
            .iter()
            .enumerate()
            .map(|(index, entry)| match entry {
                MenuEntry::Separator => div()
                    .h(px(1.))
                    .mx(Space::SM)
                    .my(Space::XS)
                    .flex_none()
                    .bg(border_style(BorderRole::Hairline).color)
                    .into_any_element(),
                MenuEntry::Item(item) => self.row(index, item, leads, select.clone()),
            })
            .collect();

        let highlighted = self.highlighted.clone();
        let on_tab = dismiss.clone();
        self.popover.render_card(
            window,
            move |window, cx| dismiss(window, cx),
            move |card| {
                card.role(gpui::Role::Menu)
                    .p(Space::XS)
                    .flex()
                    .flex_col()
                    .on_key_down(move |event: &KeyDownEvent, window, cx| {
                        if event.keystroke.modifiers.modified() {
                            return;
                        }
                        let current = highlighted.get();
                        match event.keystroke.key.as_str() {
                            "down" => highlighted.set(step(&selectable, current, true)),
                            "up" => highlighted.set(step(&selectable, current, false)),
                            "home" => highlighted.set(step(&selectable, None, true)),
                            "end" => highlighted.set(step(&selectable, None, false)),
                            "enter" | "space" => {
                                if let Some(index) =
                                    current.filter(|i| selectable.get(*i) == Some(&true))
                                {
                                    select(index, window, cx);
                                }
                            }
                            "tab" => on_tab(window, cx),
                            _ => return,
                        }
                        window.prevent_default();
                        cx.stop_propagation();
                        window.refresh();
                    })
                    .children(rows)
            },
        )
    }

    fn row(&self, index: usize, item: &MenuItem, leads: bool, select: Select) -> gpui::AnyElement {
        let active = !item.disabled && self.highlighted.get() == Some(index);
        let ink = match (item.disabled, item.destructive) {
            (true, _) => Role::Disabled,
            (false, true) => Role::Error,
            (false, false) => Role::Body,
        };
        let quiet = if item.disabled {
            Role::Disabled
        } else {
            Role::Muted
        };
        let lead = match (item.checked, item.icon) {
            (Some(true), _) => Some(icon_view(Icon::Check, 16., Role::Accent).into_any_element()),
            (None, Some(icon)) => Some(icon_view(icon, 16., quiet).into_any_element()),
            _ => leads.then(|| div().size(px(16.)).flex_none().into_any_element()),
        };
        let highlighted = self.highlighted.clone();
        apply_text(div(), TextRole::Label)
            .id(("menu-item", index))
            .role(if item.checked.is_some() {
                gpui::Role::MenuItemCheckBox
            } else {
                gpui::Role::MenuItem
            })
            .aria_label(item.label.clone())
            .when_some(item.checked, |row, checked| {
                row.aria_toggled(if checked {
                    gpui::Toggled::True
                } else {
                    gpui::Toggled::False
                })
            })
            .when(active, |row| {
                row.aria_active_descendant().bg(color(Role::Hover))
            })
            .flex_none()
            .min_h(Space::MIN_HIT_TARGET)
            .px(Space::SM)
            .py(Space::XS)
            .rounded(Shape::sm())
            .flex()
            .items_center()
            .gap(Space::SM)
            .text_color(color(ink))
            .children(lead)
            .child(
                div()
                    .flex_1()
                    .min_w(px(0.))
                    .truncate()
                    .child(item.label.clone()),
            )
            .when_some(item.shortcut.clone(), |row, shortcut| {
                row.child(
                    apply_text(div(), TextRole::Meta)
                        .flex_none()
                        .text_color(color(quiet))
                        .child(shortcut),
                )
            })
            .map(|row| {
                if item.disabled {
                    row.a11y_synthetic_children(|builder| builder.parent_node().set_disabled())
                } else {
                    row.cursor_pointer()
                        .on_mouse_move(move |_, window, _| {
                            if highlighted.replace(Some(index)) != Some(index) {
                                window.refresh();
                            }
                        })
                        .on_click(move |_, window, cx| select(index, window, cx))
                }
            })
            .into_any_element()
    }
}

type Select = Rc<dyn Fn(usize, &mut Window, &mut App)>;

/// Next selectable index, wrapping at either end.
fn step(selectable: &[bool], current: Option<usize>, forward: bool) -> Option<usize> {
    let count = selectable.len();
    (1..=count)
        .map(|offset| match (current.filter(|i| *i < count), forward) {
            (Some(at), true) => (at + offset) % count,
            (Some(at), false) => (at + count - offset) % count,
            (None, true) => offset - 1,
            (None, false) => count - offset,
        })
        .find(|index| selectable[*index])
}

/// Labelled value that opens its `options` as an attached, checked menu.
///
/// `on_toggle` opens or closes `menu`; open it with `Some(selected)` so the
/// keyboard starts at the current value. `on_select` receives the new index.
#[allow(clippy::too_many_arguments)]
pub fn select_field(
    menu: &PopupMenu,
    window: &mut Window,
    id: impl Into<ElementId>,
    label: &'static str,
    options: &[SharedString],
    selected: usize,
    on_toggle: impl Fn(&mut Window, &mut App) + 'static,
    on_select: impl Fn(usize, &mut Window, &mut App) + 'static,
) -> Div {
    let entries: Vec<MenuEntry> = options
        .iter()
        .enumerate()
        .map(|(index, option)| {
            MenuItem::new(option.clone())
                .checked(index == selected)
                .into()
        })
        .collect();
    let toggle = Rc::new(on_toggle);
    let dismiss = toggle.clone();
    let value = options.get(selected).cloned().unwrap_or_default();
    let list = menu.render(window, &entries, on_select, move |window, cx| {
        dismiss(window, cx)
    });
    menu.trigger(
        select_button(id, label, value)
            .role(gpui::Role::ComboBox)
            .aria_label(label)
            .aria_expanded(menu.is_open())
            .on_click(move |_, window, cx| toggle(window, cx)),
    )
    .children(list)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn navigation_wraps_and_skips_separators_and_disabled_entries() {
        let rows = [false, true, false, true];
        assert_eq!(step(&rows, None, true), Some(1));
        assert_eq!(step(&rows, None, false), Some(3));
        assert_eq!(step(&rows, Some(1), true), Some(3));
        assert_eq!(step(&rows, Some(3), true), Some(1));
        assert_eq!(step(&rows, Some(1), false), Some(3));
        assert_eq!(step(&rows, Some(9), true), Some(1));
        assert_eq!(step(&[false, false], None, true), None);
        assert_eq!(step(&[], None, true), None);
    }
}
