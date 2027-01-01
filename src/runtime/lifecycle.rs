//! Opening, readiness, focus, dismissal, input-region, and handoff helpers for native surfaces.

use crate::surfaces::presence;
use gpui::{App, Bounds, Pixels, Render, Window, WindowHandle};

/// Whether the surface behind `handle` is open and staying (not already dismissing or gone).
pub fn is_surface_open<V: Render>(handle: Option<WindowHandle<V>>, cx: &App) -> bool {
    handle.is_some_and(|handle| {
        handle.read_with(cx, |_, _| true).is_ok()
            && cx
                .windows()
                .iter()
                .any(|w| w.window_id() == handle.window_id())
    }) && handle.is_some_and(|handle| {
        let id = handle.window_id();
        presence::is_window_id_open(id, cx)
    })
}

/// Animate-dismiss the surface behind `handle` if it is still alive.
pub fn dismiss_surface<V: Render>(handle: Option<WindowHandle<V>>, cx: &mut App) {
    if let Some(handle) = handle {
        let _ = handle.update(cx, |_, window, cx| presence::dismiss(window, cx));
    }
}

/// Immediately remove the native window behind `handle` if it is still alive.
pub fn close_surface<V: Render>(handle: Option<WindowHandle<V>>, cx: &mut App) {
    if let Some(handle) = handle {
        let _ = handle.update(cx, |_, window, _| window.remove_window());
    }
}

/// Dismiss an open surface or recall a dismissing one; returns `false` if no live surface exists.
pub fn toggle_surface<V: Render>(handle: Option<WindowHandle<V>>, cx: &mut App) -> bool {
    handle.is_some_and(|handle| {
        handle
            .update(cx, |_, window, cx| {
                if presence::is_open(window, cx) {
                    presence::dismiss(window, cx);
                } else {
                    presence::recall(window, cx);
                }
            })
            .is_ok()
    })
}

/// Request focus/activation for a live native surface.
pub fn focus_surface<V: Render>(handle: WindowHandle<V>, cx: &mut App) {
    let _ = handle.update(cx, |_, window, _| window.activate_window());
}

/// Toggle full click-through on a native surface (`true` ignores all pointer input).
pub fn set_pass_through(window: &mut Window, pass_through: bool) {
    if pass_through {
        window.set_input_region(Some(&[]));
    } else {
        window.set_input_region(None);
    }
}

/// Restrict pointer input on a native surface to the given logical regions.
pub fn set_input_bounds(window: &mut Window, regions: &[Bounds<Pixels>]) {
    window.set_input_region(Some(regions));
}

/// Run `on_ready` once `window` has painted two frames, suitable for handing off
/// focus or closing a predecessor surface without a visible gap.
pub fn after_painted(window: &mut Window, on_ready: impl FnOnce(&mut Window, &mut App) + 'static) {
    window.on_next_frame(move |window, _| {
        window.on_next_frame(on_ready);
        window.refresh();
    });
}
