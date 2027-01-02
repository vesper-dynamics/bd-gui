//! Opening and closing shared by every temporary surface. A surface moves out
//! of its origin, returns to it, and turns around from wherever it is when the
//! person changes their mind. A window closed here removes itself once gone.
use crate::motion::{LEAVE, MotionKind, MotionPolicy, MotionValue};
use gpui::{App, Context, Div, Global, Window, WindowId, prelude::*, px};
use std::{collections::HashMap, time::Instant};

/// Whether something is open, and how much of it shows right now.
#[derive(Clone, Copy, Debug)]
pub struct Presence {
    shown: MotionValue,
    open: bool,
}

impl Presence {
    /// Hidden, and about to open.
    pub fn opening(policy: MotionPolicy, now: Instant) -> Self {
        let mut presence = Self {
            shown: MotionValue::new(0., now),
            open: false,
        };
        presence.set(true, policy, now);
        presence
    }
    /// Open or close from the current position. Repeating a request does nothing.
    pub fn set(&mut self, open: bool, policy: MotionPolicy, now: Instant) {
        self.open = open;
        let (target, kind) = if open {
            (1., MotionKind::Reveal)
        } else {
            (0., MotionKind::Dismiss)
        };
        self.shown.retarget_with(target, kind, policy, now);
    }
    /// Open or opening, rather than on its way out.
    pub fn is_open(&self) -> bool {
        self.open
    }
    /// From 0, hidden, to 1, fully shown.
    pub fn amount(&self, now: Instant) -> f32 {
        self.shown.value(now).clamp(0., 1.)
    }
    /// Another frame is needed.
    pub fn is_moving(&self, now: Instant) -> bool {
        self.shown.is_moving(now)
    }
    /// Closed, with nothing left to show.
    pub fn is_gone(&self, now: Instant) -> bool {
        !self.open && !self.is_moving(now)
    }
}

#[derive(Default)]
struct Windows(HashMap<WindowId, Presence>);
impl Global for Windows {}

fn id(window: &Window) -> WindowId {
    window.window_handle().window_id()
}

/// Whether this window is staying. One that never used [`present`] always is.
pub fn is_open(window: &Window, cx: &App) -> bool {
    is_window_id_open(id(window), cx)
}

/// Whether the window with `window_id` is staying rather than dismissing.
pub(crate) fn is_window_id_open(window_id: WindowId, cx: &App) -> bool {
    cx.try_global::<Windows>()
        .and_then(|windows| windows.0.get(&window_id))
        .is_none_or(Presence::is_open)
}

/// Draw a whole window's content at its current place between hidden and
/// shown. `slide` is how far, in pixels downwards, it starts from its place.
pub fn present(content: Div, slide: f32, window: &mut Window, cx: &mut App) -> Div {
    let (now, policy, id) = (Instant::now(), MotionPolicy::from_app(cx), id(window));
    if !cx.default_global::<Windows>().0.contains_key(&id) {
        let live: Vec<_> = cx.windows().iter().map(|w| w.window_id()).collect();
        let windows = &mut cx.global_mut::<Windows>().0;
        windows.retain(|known, _| live.contains(known));
        windows.insert(id, Presence::opening(policy, now));
    }
    let presence = cx.global::<Windows>().0[&id];
    if presence.is_moving(now) {
        window.request_animation_frame();
    }
    let amount = presence.amount(now);
    content
        .relative()
        .top(px(slide * (1. - amount)))
        .opacity(amount)
        .when(!presence.is_open(), |d| {
            // What is leaving no longer acts on keys.
            d.capture_key_down(|_, window, cx| {
                window.prevent_default();
                cx.stop_propagation();
            })
        })
}

/// Close this window the way it opened. Clicks pass through it at once.
/// A window that never used [`present`] simply closes.
pub fn dismiss(window: &mut Window, cx: &mut App) {
    let (now, policy, id) = (Instant::now(), MotionPolicy::from_app(cx), id(window));
    let Some(presence) = cx.default_global::<Windows>().0.get_mut(&id) else {
        window.remove_window();
        return;
    };
    if !presence.is_open() {
        return;
    }
    presence.set(false, policy, now);
    if remove_if_gone(window, cx) {
        return;
    }
    window.set_input_region(Some(&[]));
    window.refresh();
    // A hidden window gets no frames, so a timer ends it rather than drawing.
    window
        .spawn(cx, async move |cx| {
            loop {
                cx.background_executor().timer(LEAVE).await;
                let done =
                    cx.update(|window, cx| is_open(window, cx) || remove_if_gone(window, cx));
                if done.unwrap_or(true) {
                    return;
                }
            }
        })
        .detach();
}

/// Close this window once another takes the keyboard from it, if `leaves` agrees.
pub fn leave_with_focus<V: 'static>(
    window: &mut Window,
    cx: &mut Context<V>,
    leaves: impl Fn(&V, &App) -> bool + 'static,
) {
    cx.observe_window_activation(window, move |view, window, cx| {
        if !window.is_window_active() && leaves(view, cx) {
            dismiss(window, cx);
        }
    })
    .detach();
}

/// Bring back a window that is on its way out, from where it is.
pub fn recall(window: &mut Window, cx: &mut App) {
    let (now, policy, id) = (Instant::now(), MotionPolicy::from_app(cx), id(window));
    if let Some(presence) = cx.default_global::<Windows>().0.get_mut(&id)
        && !presence.is_open()
    {
        presence.set(true, policy, now);
        window.set_input_region(None);
        window.refresh();
    }
}

fn remove_if_gone(window: &mut Window, cx: &mut App) -> bool {
    let (now, id) = (Instant::now(), id(window));
    let windows = &mut cx.default_global::<Windows>().0;
    let gone = windows
        .get(&id)
        .is_none_or(|presence| presence.is_gone(now));
    if gone {
        windows.remove(&id);
        window.remove_window();
    }
    gone
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::motion::ENTER;

    #[test]
    fn closes_and_turns_around_from_where_it_is() {
        let start = Instant::now();
        let mut presence = Presence::opening(MotionPolicy::standard(), start);
        assert!(presence.is_open() && presence.amount(start) == 0.);
        let shown = start + ENTER;
        assert_eq!(presence.amount(shown), 1.);
        assert!(!presence.is_moving(shown));

        presence.set(false, MotionPolicy::standard(), shown);
        let halfway = shown + LEAVE / 2;
        let seen = presence.amount(halfway);
        assert!(seen > 0. && seen < 1. && !presence.is_gone(halfway));
        presence.set(true, MotionPolicy::standard(), halfway);
        assert_eq!(presence.amount(halfway), seen);
        assert_eq!(presence.amount(halfway + ENTER), 1.);

        presence.set(false, MotionPolicy::standard(), halfway + ENTER);
        assert!(presence.is_gone(halfway + ENTER + LEAVE));
    }

    #[test]
    fn reduced_motion_opens_and_closes_at_once() {
        let now = Instant::now();
        let mut presence = Presence::opening(MotionPolicy::reduced(), now);
        assert_eq!(presence.amount(now), 1.);
        presence.set(false, MotionPolicy::reduced(), now);
        assert!(presence.is_gone(now));
    }
}
