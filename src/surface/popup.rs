//! Parent-relative popup placement. Hosts choose dismissal and focus behavior;
//! unsupported native popups must be handled explicitly.

use super::LogicalSize;
use gpui::{
    AnyWindowHandle, Bounds, Pixels, WindowBounds, WindowKind, WindowOptions, point,
    popup::{PopupAnchor, PopupConstraintAdjustment, PopupGravity, PopupOptions},
    px, size,
};

/// Requested direction relative to a parent element. The platform may flip or slide it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PopupDirection {
    /// Below the start of the anchor rectangle (usual dropdown).
    Below,
    /// Above the start of the anchor rectangle.
    Above,
    /// To the right of the top of the anchor rectangle.
    Right,
}

impl PopupDirection {
    fn alignment(self) -> (PopupAnchor, PopupGravity) {
        match self {
            Self::Below => (PopupAnchor::BottomLeft, PopupGravity::BottomRight),
            Self::Above => (PopupAnchor::TopLeft, PopupGravity::TopRight),
            Self::Right => (PopupAnchor::TopRight, PopupGravity::BottomRight),
        }
    }
}

/// Controls native input ownership of a popup.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PopupInput {
    /// Passive surface (e.g. tooltip), no focus or input grab.
    Passive,
    /// Native menu grab, only requested directly from the triggering pointer-down.
    MenuGrab,
}

/// Request a parent-relative popup; the host owns the popup content and fallback.
/// No screen-coordinate guessing or implicit global keyboard capture.
pub fn popup_options(
    parent: AnyWindowHandle,
    anchor: Bounds<Pixels>,
    desired: LogicalSize,
    direction: PopupDirection,
    input: PopupInput,
) -> WindowOptions {
    let (edge, gravity) = direction.alignment();
    let grab = input == PopupInput::MenuGrab;
    WindowOptions {
        window_bounds: Some(WindowBounds::Windowed(Bounds {
            origin: point(px(0.), px(0.)),
            size: size(px(desired.width()), px(desired.height())),
        })),
        titlebar: None,
        focus: grab,
        is_movable: false,
        is_resizable: false,
        is_minimizable: false,
        kind: WindowKind::AnchoredPopup(PopupOptions {
            parent,
            anchor_rect: anchor,
            anchor: edge,
            gravity,
            constraint_adjustment: PopupConstraintAdjustment::FLIP_X
                | PopupConstraintAdjustment::FLIP_Y
                | PopupConstraintAdjustment::SLIDE_X
                | PopupConstraintAdjustment::SLIDE_Y
                | PopupConstraintAdjustment::RESIZE_X
                | PopupConstraintAdjustment::RESIZE_Y,
            offset: point(px(0.), px(0.)),
            grab,
        }),
        ..Default::default()
    }
}

#[test]
fn popup_alignment_uses_parent_edges() {
    assert_eq!(
        PopupDirection::Below.alignment(),
        (PopupAnchor::BottomLeft, PopupGravity::BottomRight)
    );
    assert_eq!(
        PopupDirection::Above.alignment(),
        (PopupAnchor::TopLeft, PopupGravity::TopRight)
    );
    assert_eq!(
        PopupDirection::Right.alignment(),
        (PopupAnchor::TopRight, PopupGravity::BottomRight)
    );
}
