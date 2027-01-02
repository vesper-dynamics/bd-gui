//! Typed local drag-and-drop adapter. Dropping never moves a file or modifies
//! a collection automatically; the host validates the resulting intent.
use crate::appearance::{
    BorderRole, Elevation, Shape, Space, SurfaceRole, apply_elevation, apply_surface, border_style,
};
use bd_ui::model::Drag;
use gpui::{App, Context, Div, SharedString, Stateful, Window, div, prelude::*};

struct Preview(SharedString);
impl gpui::Render for Preview {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        apply_elevation(
            apply_surface(div(), SurfaceRole::Overlay)
                .rounded(Shape::sm())
                .px(Space::SM)
                .py(Space::XS)
                .border_1()
                .border_color(border_style(BorderRole::Emphasis).color),
            Elevation::Floating,
        )
        .child(self.0.clone())
    }
}

/// Mark a local row as a typed drag source with a visible ghost label.
pub fn source<K: Clone + 'static>(
    view: Stateful<Div>,
    drag: Drag<K>,
    label: impl Into<SharedString>,
) -> Stateful<Div> {
    let label = label.into();
    view.cursor_move()
        .on_drag(drag, move |_: &Drag<K>, _, _, cx| {
            cx.new(|_| Preview(label.clone()))
        })
}
/// Accept only the matching local payload type. The host must revalidate
/// source/target identities and revision, then apply only the intended effect.
pub fn target<K: Clone + 'static>(
    view: Stateful<Div>,
    on_drop: impl Fn(&Drag<K>, &mut Window, &mut App) + 'static,
) -> Stateful<Div> {
    view.on_drop(on_drop)
}
