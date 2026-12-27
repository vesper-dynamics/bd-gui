//! Desktop layer roles and Wayland option translation.
use super::{LogicalSize, SurfaceError, positive, validate_identifier};
#[cfg(target_os = "linux")]
use gpui::{Bounds, WindowBounds, point, px, size};
use gpui::{DisplayId, WindowOptions};

/// A desktop edge, expressed in logical rather than physical coordinates.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Edge {
    /// Top edge.
    Top,
    /// Right edge.
    Right,
    /// Bottom edge.
    Bottom,
    /// Left edge.
    Left,
}

/// A corner for passive notifications.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Corner {
    /// Top left.
    TopLeft,
    /// Top right.
    TopRight,
    /// Bottom right.
    BottomRight,
    /// Bottom left.
    BottomLeft,
}

/// Layer roles with deliberately limited input and reservation policies.
/// No role is a lock screen, login surface, or compositor itself.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum DesktopRole {
    /// Passive wallpaper stretched to one output.
    Background,
    /// Edge panel with an explicit choice to reserve its thickness.
    Panel {
        /// Edge to anchor.
        edge: Edge,
        /// Thickness in logical pixels.
        thickness: f32,
        /// Reserve the edge from ordinary maximized windows.
        reserve_space: bool,
    },
    /// A passive, non-reserving notification in a corner.
    Notification {
        /// Desired corner.
        corner: Corner,
        /// Desired extent.
        size: LogicalSize,
    },
    /// An on-demand launcher, never requesting exclusive keyboard input.
    Launcher(LogicalSize),
}

/// A named surface request suitable for a separate desktop shell process.
#[derive(Debug, Clone, PartialEq)]
pub struct DesktopSurface {
    namespace: String,
    role: DesktopRole,
}

impl DesktopSurface {
    /// Construct a validated request. No windows or system settings are changed.
    pub fn new(namespace: impl Into<String>, role: DesktopRole) -> Result<Self, SurfaceError> {
        let namespace = namespace.into();
        validate_identifier(&namespace)?;
        if let DesktopRole::Panel { thickness, .. } = role
            && !positive(thickness)
        {
            return Err(SurfaceError::InvalidDimensions);
        }
        Ok(Self { namespace, role })
    }

    /// The validated surface role.
    pub const fn role(&self) -> DesktopRole {
        self.role
    }

    /// Build layer-shell options. The compositor may reject layer-shell;
    /// the host must handle the error, not silently create an ordinary floating window.
    #[cfg(target_os = "linux")]
    pub fn options(&self, display: Option<DisplayId>) -> Result<WindowOptions, SurfaceError> {
        use gpui::{
            WindowKind,
            layer_shell::{Anchor, KeyboardInteractivity, Layer, LayerShellOptions},
        };
        let (layer, anchor, zone, keyboard, width, height) = match self.role {
            DesktopRole::Background => (
                Layer::Background,
                Anchor::all(),
                Some(px(-1.)),
                KeyboardInteractivity::None,
                0.,
                0.,
            ),
            DesktopRole::Panel {
                edge,
                thickness,
                reserve_space,
            } => {
                let (anchor, w, h) = match edge {
                    Edge::Top => (Anchor::TOP | Anchor::LEFT | Anchor::RIGHT, 0., thickness),
                    Edge::Bottom => (Anchor::BOTTOM | Anchor::LEFT | Anchor::RIGHT, 0., thickness),
                    Edge::Left => (Anchor::LEFT | Anchor::TOP | Anchor::BOTTOM, thickness, 0.),
                    Edge::Right => (Anchor::RIGHT | Anchor::TOP | Anchor::BOTTOM, thickness, 0.),
                };
                (
                    Layer::Top,
                    anchor,
                    Some(px(if reserve_space { thickness } else { 0. })),
                    KeyboardInteractivity::OnDemand,
                    w,
                    h,
                )
            }
            DesktopRole::Notification { corner, size } => {
                let anchor = match corner {
                    Corner::TopLeft => Anchor::TOP | Anchor::LEFT,
                    Corner::TopRight => Anchor::TOP | Anchor::RIGHT,
                    Corner::BottomRight => Anchor::BOTTOM | Anchor::RIGHT,
                    Corner::BottomLeft => Anchor::BOTTOM | Anchor::LEFT,
                };
                (
                    Layer::Overlay,
                    anchor,
                    Some(px(0.)),
                    KeyboardInteractivity::None,
                    size.width,
                    size.height,
                )
            }
            DesktopRole::Launcher(size) => (
                Layer::Overlay,
                Anchor::empty(),
                Some(px(0.)),
                KeyboardInteractivity::OnDemand,
                size.width,
                size.height,
            ),
        };
        Ok(WindowOptions {
            window_bounds: Some(WindowBounds::Windowed(Bounds {
                origin: point(px(0.), px(0.)),
                size: size(px(width), px(height)),
            })),
            titlebar: None,
            focus: false,
            is_resizable: false,
            is_movable: false,
            is_minimizable: false,
            display_id: display,
            app_id: Some(self.namespace.clone()),
            kind: WindowKind::LayerShell(LayerShellOptions {
                namespace: self.namespace.clone(),
                layer,
                anchor,
                exclusive_zone: zone,
                // Three anchors determine the edge without requiring layer-shell v5.
                exclusive_edge: None,
                keyboard_interactivity: keyboard,
                ..Default::default()
            }),
            ..Default::default()
        })
    }

    /// Desktop layer-shell is not available on this target.
    #[cfg(not(target_os = "linux"))]
    pub fn options(&self, _display: Option<DisplayId>) -> Result<WindowOptions, SurfaceError> {
        Err(SurfaceError::UnsupportedPlatform)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[cfg(target_os = "linux")]
    #[test]
    fn layer_roles_are_nonexclusive_and_only_panels_reserve_space() {
        use gpui::{
            WindowKind,
            layer_shell::{Anchor, KeyboardInteractivity, Layer},
        };
        for (edge, anchor, _exclusive) in [
            (
                Edge::Top,
                Anchor::TOP | Anchor::LEFT | Anchor::RIGHT,
                Anchor::TOP,
            ),
            (
                Edge::Bottom,
                Anchor::BOTTOM | Anchor::LEFT | Anchor::RIGHT,
                Anchor::BOTTOM,
            ),
            (
                Edge::Left,
                Anchor::LEFT | Anchor::TOP | Anchor::BOTTOM,
                Anchor::LEFT,
            ),
            (
                Edge::Right,
                Anchor::RIGHT | Anchor::TOP | Anchor::BOTTOM,
                Anchor::RIGHT,
            ),
        ] {
            for reserve_space in [true, false] {
                let options = DesktopSurface::new(
                    "test-panel",
                    DesktopRole::Panel {
                        edge,
                        thickness: 40.,
                        reserve_space,
                    },
                )
                .unwrap()
                .options(None)
                .unwrap();
                assert!(!options.focus && !options.is_resizable && !options.is_movable);
                let bounds = options.window_bounds.unwrap().get_bounds();
                let (w, h) = if matches!(edge, Edge::Top | Edge::Bottom) {
                    (0., 40.)
                } else {
                    (40., 0.)
                };
                assert_eq!(bounds.size, size(px(w), px(h)));
                let WindowKind::LayerShell(layer) = options.kind else {
                    panic!("not a layer");
                };
                assert_eq!(layer.anchor, anchor);
                assert_eq!(layer.exclusive_edge, None);
                assert_eq!(
                    layer.exclusive_zone,
                    Some(px(if reserve_space { 40. } else { 0. }))
                );
                assert_eq!(
                    layer.keyboard_interactivity,
                    KeyboardInteractivity::OnDemand
                );
            }
        }
        for (role, expected_layer, keyboard) in [
            (
                DesktopRole::Background,
                Layer::Background,
                KeyboardInteractivity::None,
            ),
            (
                DesktopRole::Notification {
                    corner: Corner::TopRight,
                    size: LogicalSize::new(300., 100.).unwrap(),
                },
                Layer::Overlay,
                KeyboardInteractivity::None,
            ),
            (
                DesktopRole::Launcher(LogicalSize::new(480., 320.).unwrap()),
                Layer::Overlay,
                KeyboardInteractivity::OnDemand,
            ),
        ] {
            let options = DesktopSurface::new("test", role)
                .unwrap()
                .options(None)
                .unwrap();
            assert!(!options.focus);
            let WindowKind::LayerShell(layer) = options.kind else {
                panic!("not a layer");
            };
            assert_eq!(layer.layer, expected_layer);
            assert_eq!(layer.keyboard_interactivity, keyboard);
            assert!(layer.exclusive_zone.unwrap() <= px(0.));
        }
    }
}
