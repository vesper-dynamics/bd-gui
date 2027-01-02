//! Anchored, reversible compact and expanded presentations of one ongoing task.
use crate::{
    Role, Shape, color,
    motion::{MotionKind, MotionPolicy, MotionValue},
};
use gpui::{Div, IntoElement, Window, div, prelude::*, px};
use std::time::Instant;

/// The intended presentation of an island, independent of the activity's state.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum IslandState {
    /// No visible or interactive island after its exit transition.
    Dismissed,
    /// Compact information and immediately relevant actions.
    Compact,
    /// A deeper interactive presentation of the same activity.
    Expanded,
}

/// The vertical edge from which the island grows into its parent surface.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum IslandAnchor {
    /// Grow downward from the top edge.
    Top,
    /// Grow upward from the bottom edge.
    Bottom,
}

/// Horizontal anchor for the compact control and its expanding body.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum IslandAlignment {
    /// Keep the left edge and compact controls stationary.
    Leading,
    /// Grow equally around the center.
    #[default]
    Center,
    /// Keep the right edge and compact controls stationary.
    Trailing,
}

/// Animated island geometry. The host retains the activity and its views;
/// changing the presentation does not start, stop or recreate the activity.
pub struct Island {
    anchor: IslandAnchor,
    alignment: IslandAlignment,
    compact: (f32, f32),
    expanded: (f32, f32),
    width: MotionValue,
    height: MotionValue,
    alpha: MotionValue,
}

impl Island {
    /// Start compact, with the supplied compact and expanded (width, height)
    /// in logical pixels. Expanded dimensions never shrink the compact row.
    pub fn new(anchor: IslandAnchor, compact: (f32, f32), expanded: (f32, f32)) -> Self {
        let compact = (compact.0.max(1.), compact.1.max(1.));
        let expanded = (expanded.0.max(compact.0), expanded.1.max(compact.1));
        let now = Instant::now();
        Self {
            anchor,
            alignment: IslandAlignment::Center,
            compact,
            expanded,
            width: MotionValue::new(compact.0, now),
            height: MotionValue::new(compact.1, now),
            alpha: MotionValue::new(1., now),
        }
    }

    /// Place the compact control at a stable horizontal edge or center.
    /// Expanded content grows away from that origin without shifting the row.
    pub fn with_alignment(mut self, alignment: IslandAlignment) -> Self {
        self.alignment = alignment;
        self
    }

    fn sample(
        &mut self,
        state: IslandState,
        available: (f32, f32),
        policy: MotionPolicy,
        now: Instant,
    ) -> (f32, f32, f32) {
        let (width, height, alpha, kind) = match state {
            IslandState::Dismissed => (self.compact.0, 0., 0., MotionKind::Dismiss),
            IslandState::Compact => (
                self.compact.0,
                self.compact.1,
                1.,
                if self.alpha.value(now) == 0. {
                    MotionKind::Reveal
                } else {
                    MotionKind::Morph
                },
            ),
            IslandState::Expanded => (self.expanded.0, self.expanded.1, 1., MotionKind::Morph),
        };
        self.width
            .retarget_with(width.min(available.0), kind, policy, now);
        self.height
            .retarget_with(height.min(available.1), kind, policy, now);
        self.alpha.retarget_with(alpha, kind, policy, now);
        (
            self.width.value(now).clamp(0., available.0),
            self.height.value(now).clamp(0., available.1),
            self.alpha.value(now).clamp(0., 1.),
        )
    }

    fn is_moving(&self, now: Instant) -> bool {
        self.width.is_moving(now) || self.height.is_moving(now) || self.alpha.is_moving(now)
    }

    /// Compose an overlay inside a window-wide relative parent. The compact row
    /// remains anchored to its chosen edge and the body grows inward. Supply
    /// persistent entities or stable element identities for editable contents.
    /// Place the returned element after the primary work; only the island itself
    /// occludes input. A fully dismissed island has no render or input tree.
    pub fn render(
        &mut self,
        window: &mut Window,
        state: IslandState,
        policy: MotionPolicy,
        compact: impl IntoElement,
        expanded: impl IntoElement,
    ) -> Option<Div> {
        let margin = 16.;
        let viewport = window.viewport_size();
        let available = (
            (f32::from(viewport.width) - 2. * margin).max(0.),
            (f32::from(viewport.height) - 2. * margin).max(0.),
        );
        let now = Instant::now();
        let (width, height, alpha) = self.sample(state, available, policy, now);
        if self.is_moving(now) {
            window.request_animation_frame();
        }
        if height <= 0. || alpha <= 0. || width <= 0. {
            return None;
        }
        let compact_height = self.compact.1.min(height);
        let body_height = (height - compact_height).max(0.);
        let row = div()
            .w(px(self.compact.0.min(width)))
            .h(px(compact_height))
            .flex_none()
            .overflow_hidden()
            .child(compact);
        let body = div()
            .w_full()
            .h(px(body_height))
            .flex_none()
            .overflow_hidden()
            .child(expanded);
        // Derive the corner radius from the displayed geometry, not the
        // requested state, so the capsule never snaps into a rectangular card.
        let radius = corner_radius(
            compact_height,
            body_height,
            self.expanded.1 - self.compact.1,
        );
        let mut panel = div()
            .w(px(width))
            .h(px(height))
            .flex_none()
            .flex()
            .flex_col()
            .when(self.alignment == IslandAlignment::Leading, |d| {
                d.items_start()
            })
            .when(self.alignment == IslandAlignment::Center, |d| {
                d.items_center()
            })
            .when(self.alignment == IslandAlignment::Trailing, |d| {
                d.items_end()
            })
            .overflow_hidden()
            .occlude()
            .bg(color(Role::Panel))
            .border_1()
            .border_color(color(Role::Border))
            .rounded(px(radius))
            .opacity(alpha);
        panel = match self.anchor {
            IslandAnchor::Top => panel.child(row).when(body_height > 0., |d| d.child(body)),
            IslandAnchor::Bottom => panel.when(body_height > 0., |d| d.child(body)).child(row),
        };
        let outer = div()
            .absolute()
            .left(px(margin))
            .right(px(margin))
            .flex()
            .when(self.alignment == IslandAlignment::Leading, |d| {
                d.justify_start()
            })
            .when(self.alignment == IslandAlignment::Center, |d| {
                d.justify_center()
            })
            .when(self.alignment == IslandAlignment::Trailing, |d| {
                d.justify_end()
            })
            .child(panel);
        Some(match self.anchor {
            IslandAnchor::Top => outer.top(px(margin)),
            IslandAnchor::Bottom => outer.bottom(px(margin)),
        })
    }
}

// A compact pill and its expanded sheet are two forms of the same material.
fn corner_radius(compact_height: f32, body_height: f32, full_body_height: f32) -> f32 {
    let compact_radius = compact_height / 2.;
    let progress = if full_body_height > 0. {
        (body_height / full_body_height).clamp(0., 1.)
    } else {
        0.
    };
    let expanded_radius = f32::from(Shape::lg()).min(compact_radius);
    compact_radius + (expanded_radius - compact_radius) * progress
}

/// Lightweight floating control capsule in a full-width band. The host overlays the band
/// at the edge it wants; the capsule neither shifts content nor takes keyboard focus.
pub fn control_island(alignment: IslandAlignment, content: impl IntoElement) -> Div {
    let capsule = crate::appearance::apply_elevation(
        crate::appearance::apply_surface(div(), crate::appearance::SurfaceRole::Overlay)
            .occlude()
            .flex()
            .items_center()
            .gap(crate::appearance::Space::XS)
            .px(crate::appearance::Space::MD)
            .py(crate::appearance::Space::XS)
            .rounded(Shape::full())
            .child(content),
        crate::appearance::Elevation::Floating,
    );
    let mut band = div().w_full().flex().p(crate::appearance::Space::MD);
    band = match alignment {
        IslandAlignment::Leading => band.justify_start(),
        IslandAlignment::Center => band.justify_center(),
        IslandAlignment::Trailing => band.justify_end(),
    };
    band.child(capsule)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::motion::{LEAVE, MORPH};

    #[test]
    fn capsule_corners_follow_displayed_geometry() {
        assert_eq!(corner_radius(48., 0., 160.), 24.);
        assert_eq!(corner_radius(48., 80., 160.), 20.);
        assert_eq!(corner_radius(48., 160., 160.), 16.);
        assert_eq!(corner_radius(48., 0., 0.), 24.);
    }

    #[test]
    fn interruption_dismissal_and_reveal_retain_sampled_geometry() {
        let mut island = Island::new(IslandAnchor::Bottom, (240., 48.), (480., 240.));
        let now = Instant::now();
        let available = (900., 700.);
        assert_eq!(
            island.sample(
                IslandState::Expanded,
                available,
                MotionPolicy::standard(),
                now
            ),
            (240., 48., 1.)
        );
        let mid = now + MORPH / 2;
        let sampled = island.sample(
            IslandState::Expanded,
            available,
            MotionPolicy::standard(),
            mid,
        );
        assert!(sampled.0 > 240. && sampled.0 < 480. && sampled.1 > 48.);
        assert_eq!(
            island.sample(
                IslandState::Dismissed,
                available,
                MotionPolicy::standard(),
                mid
            ),
            sampled
        );
        let settled = mid + LEAVE;
        assert_eq!(
            island.sample(
                IslandState::Dismissed,
                available,
                MotionPolicy::standard(),
                settled
            ),
            (240., 0., 0.)
        );
        assert!(!island.is_moving(settled));
        assert_eq!(
            island.sample(
                IslandState::Compact,
                available,
                MotionPolicy::reduced(),
                settled
            ),
            (240., 48., 1.)
        );
        assert_eq!(
            island.sample(
                IslandState::Expanded,
                (320., 200.),
                MotionPolicy::reduced(),
                settled
            ),
            (320., 200., 1.)
        );
    }
}
