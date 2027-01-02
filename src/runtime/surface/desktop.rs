//! Desktop layer roles and Wayland option translation.
use super::{LogicalSize, SurfaceError, positive, validate_identifier};
#[cfg(target_os = "linux")]
use gpui::{Bounds, WindowBackgroundAppearance, WindowBounds, point, px, size};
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

/// Logical pixel margins applied around a layer-shell surface.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct LayerMargins {
    /// Top inset in logical pixels.
    pub top: f32,
    /// Right inset in logical pixels.
    pub right: f32,
    /// Bottom inset in logical pixels.
    pub bottom: f32,
    /// Left inset in logical pixels.
    pub left: f32,
}

impl LayerMargins {
    /// Zero margins on all sides.
    pub const ZERO: Self = Self {
        top: 0.,
        right: 0.,
        bottom: 0.,
        left: 0.,
    };

    /// Validate non-negative finite margins (0..=32768 logical pixels).
    pub fn try_new(top: f32, right: f32, bottom: f32, left: f32) -> Result<Self, SurfaceError> {
        if [top, right, bottom, left]
            .into_iter()
            .all(|v| v.is_finite() && (0.0..=32_768.0).contains(&v))
        {
            Ok(Self {
                top,
                right,
                bottom,
                left,
            })
        } else {
            Err(SurfaceError::InvalidDimensions)
        }
    }
}

/// Explicit keyboard interactivity policy for a desktop layer surface.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LayerKeyboard {
    /// Never receives keyboard focus (e.g. wallpaper, passive OSD/notification).
    None,
    /// Receives keyboard focus when explicitly clicked or activated.
    OnDemand,
    /// Takes keyboard focus while open (e.g. detached interactive panel, overview, launcher).
    Exclusive,
}

/// Layer roles with explicit input and reservation policies.
/// No role is a lock screen, login surface, or compositor itself.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum DesktopRole {
    /// Passive wallpaper stretched to one output.
    Background,
    /// Full-span edge panel with an explicit choice to reserve its thickness.
    Panel {
        /// Edge to anchor.
        edge: Edge,
        /// Thickness in logical pixels.
        thickness: f32,
        /// Reserve the edge from ordinary maximized windows.
        reserve_space: bool,
    },
    /// Bounded dock centered on one edge with optional space reservation.
    Dock {
        /// Edge to anchor.
        edge: Edge,
        /// Desired dock extent.
        size: LogicalSize,
        /// Reserve the dock thickness from ordinary maximized windows.
        reserve_space: bool,
    },
    /// A passive, non-reserving notification in a corner.
    Notification {
        /// Desired corner.
        corner: Corner,
        /// Desired extent.
        size: LogicalSize,
    },
    /// A passive, non-reserving overlay centered along one edge (e.g. OSD).
    EdgeOverlay {
        /// Edge to anchor.
        edge: Edge,
        /// Distance from the anchored edge in logical pixels.
        margin: f32,
        /// Desired extent.
        size: LogicalSize,
    },
    /// An edge-anchored detached popover or panel placed at a logical offset from the left edge.
    Detached {
        /// Top or bottom edge to anchor (`Left`/`Right` anchor to that edge with `offset_x` as top offset).
        edge: Edge,
        /// Offset along the anchored edge in logical pixels.
        offset: f32,
        /// Distance from the anchored edge in logical pixels.
        margin: f32,
        /// Desired extent.
        size: LogicalSize,
    },
    /// An on-demand launcher centered on the output.
    Launcher(LogicalSize),
}

/// A named surface request suitable for a separate desktop shell process.
#[derive(Debug, Clone, PartialEq)]
pub struct DesktopSurface {
    namespace: String,
    role: DesktopRole,
    transparent: bool,
    margins: Option<LayerMargins>,
    exclusive_zone: Option<f32>,
    keyboard: Option<LayerKeyboard>,
}

fn non_negative(value: f32) -> bool {
    value.is_finite() && (0.0..=32_768.0).contains(&value)
}

impl DesktopSurface {
    /// Construct a validated request. No windows or system settings are changed.
    pub fn try_new(namespace: impl Into<String>, role: DesktopRole) -> Result<Self, SurfaceError> {
        let namespace = namespace.into();
        validate_identifier(&namespace)?;
        match role {
            DesktopRole::Panel { thickness, .. } if !positive(thickness) => {
                return Err(SurfaceError::InvalidDimensions);
            }
            DesktopRole::EdgeOverlay { margin, .. } if !non_negative(margin) => {
                return Err(SurfaceError::InvalidDimensions);
            }
            DesktopRole::Detached { offset, margin, .. }
                if !non_negative(offset) || !non_negative(margin) =>
            {
                return Err(SurfaceError::InvalidDimensions);
            }
            _ => {}
        }
        let transparent = matches!(role, DesktopRole::Detached { .. });
        Ok(Self {
            namespace,
            role,
            transparent,
            margins: None,
            exclusive_zone: None,
            keyboard: None,
        })
    }

    /// The validated surface role.
    pub const fn role(&self) -> DesktopRole {
        self.role
    }

    /// Request a transparent layer background (for rounded or floating chrome).
    pub const fn with_transparent(mut self, transparent: bool) -> Self {
        self.transparent = transparent;
        self
    }

    /// Apply explicit logical pixel margins to the layer surface.
    pub const fn with_margins(mut self, margins: LayerMargins) -> Self {
        self.margins = Some(margins);
        self
    }

    /// Override the reserved exclusive zone in logical pixels (must be finite and >= -1).
    pub fn with_exclusive_zone(mut self, zone: f32) -> Result<Self, SurfaceError> {
        if zone.is_finite() && (-1.0..=32_768.0).contains(&zone) {
            self.exclusive_zone = Some(zone);
            Ok(self)
        } else {
            Err(SurfaceError::InvalidDimensions)
        }
    }

    /// Override the keyboard interactivity policy for this layer surface.
    pub const fn with_keyboard(mut self, keyboard: LayerKeyboard) -> Self {
        self.keyboard = Some(keyboard);
        self
    }

    /// Build layer-shell options. The compositor may reject layer-shell;
    /// the host must handle the error, not silently create an ordinary floating window.
    #[cfg(target_os = "linux")]
    pub fn options(&self, display: Option<DisplayId>) -> Result<WindowOptions, SurfaceError> {
        use gpui::{
            WindowKind,
            layer_shell::{Anchor, KeyboardInteractivity, Layer, LayerShellOptions},
        };
        let (layer, anchor, default_zone, default_keyboard, default_margins, width, height) =
            match self.role {
                DesktopRole::Background => (
                    Layer::Background,
                    Anchor::all(),
                    -1.,
                    LayerKeyboard::None,
                    None,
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
                        Edge::Bottom => {
                            (Anchor::BOTTOM | Anchor::LEFT | Anchor::RIGHT, 0., thickness)
                        }
                        Edge::Left => (Anchor::LEFT | Anchor::TOP | Anchor::BOTTOM, thickness, 0.),
                        Edge::Right => {
                            (Anchor::RIGHT | Anchor::TOP | Anchor::BOTTOM, thickness, 0.)
                        }
                    };
                    (
                        Layer::Top,
                        anchor,
                        if reserve_space { thickness } else { 0. },
                        LayerKeyboard::OnDemand,
                        None,
                        w,
                        h,
                    )
                }
                DesktopRole::Dock {
                    edge,
                    size,
                    reserve_space,
                } => {
                    let (anchor, thickness) = match edge {
                        Edge::Top => (Anchor::TOP, size.height),
                        Edge::Bottom => (Anchor::BOTTOM, size.height),
                        Edge::Left => (Anchor::LEFT, size.width),
                        Edge::Right => (Anchor::RIGHT, size.width),
                    };
                    (
                        Layer::Top,
                        anchor,
                        if reserve_space { thickness } else { 0. },
                        LayerKeyboard::OnDemand,
                        None,
                        size.width,
                        size.height,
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
                        0.,
                        LayerKeyboard::None,
                        None,
                        size.width,
                        size.height,
                    )
                }
                DesktopRole::EdgeOverlay { edge, margin, size } => {
                    let (anchor, m) = match edge {
                        Edge::Top => (
                            Anchor::TOP,
                            LayerMargins {
                                top: margin,
                                ..LayerMargins::ZERO
                            },
                        ),
                        Edge::Bottom => (
                            Anchor::BOTTOM,
                            LayerMargins {
                                bottom: margin,
                                ..LayerMargins::ZERO
                            },
                        ),
                        Edge::Left => (
                            Anchor::LEFT,
                            LayerMargins {
                                left: margin,
                                ..LayerMargins::ZERO
                            },
                        ),
                        Edge::Right => (
                            Anchor::RIGHT,
                            LayerMargins {
                                right: margin,
                                ..LayerMargins::ZERO
                            },
                        ),
                    };
                    (
                        Layer::Overlay,
                        anchor,
                        0.,
                        LayerKeyboard::None,
                        Some(m),
                        size.width,
                        size.height,
                    )
                }
                DesktopRole::Detached {
                    edge,
                    offset,
                    margin,
                    size,
                } => {
                    let (anchor, m) = match edge {
                        Edge::Top => (
                            Anchor::LEFT | Anchor::TOP,
                            LayerMargins {
                                top: margin,
                                left: offset,
                                ..LayerMargins::ZERO
                            },
                        ),
                        Edge::Bottom => (
                            Anchor::LEFT | Anchor::BOTTOM,
                            LayerMargins {
                                bottom: margin,
                                left: offset,
                                ..LayerMargins::ZERO
                            },
                        ),
                        Edge::Left => (
                            Anchor::TOP | Anchor::LEFT,
                            LayerMargins {
                                top: offset,
                                left: margin,
                                ..LayerMargins::ZERO
                            },
                        ),
                        Edge::Right => (
                            Anchor::TOP | Anchor::RIGHT,
                            LayerMargins {
                                top: offset,
                                right: margin,
                                ..LayerMargins::ZERO
                            },
                        ),
                    };
                    (
                        Layer::Overlay,
                        anchor,
                        0.,
                        LayerKeyboard::OnDemand,
                        Some(m),
                        size.width,
                        size.height,
                    )
                }
                DesktopRole::Launcher(size) => (
                    Layer::Overlay,
                    Anchor::empty(),
                    0.,
                    LayerKeyboard::OnDemand,
                    None,
                    size.width,
                    size.height,
                ),
            };
        let keyboard = match self.keyboard.unwrap_or(default_keyboard) {
            LayerKeyboard::None => KeyboardInteractivity::None,
            LayerKeyboard::OnDemand => KeyboardInteractivity::OnDemand,
            LayerKeyboard::Exclusive => KeyboardInteractivity::Exclusive,
        };
        let margins = self
            .margins
            .or(default_margins)
            .map(|m| (px(m.top), px(m.right), px(m.bottom), px(m.left)));
        let zone = self.exclusive_zone.unwrap_or(default_zone);
        let mut options = WindowOptions {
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
                exclusive_zone: Some(px(zone)),
                // Three anchors determine the edge without requiring layer-shell v5.
                exclusive_edge: None,
                keyboard_interactivity: keyboard,
                margin: margins,
            }),
            ..Default::default()
        };
        if self.transparent {
            options.window_background = WindowBackgroundAppearance::Transparent;
        }
        Ok(options)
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
                let options = DesktopSurface::try_new(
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
                    size: LogicalSize::try_new(300., 100.).unwrap(),
                },
                Layer::Overlay,
                KeyboardInteractivity::None,
            ),
            (
                DesktopRole::Launcher(LogicalSize::try_new(480., 320.).unwrap()),
                Layer::Overlay,
                KeyboardInteractivity::OnDemand,
            ),
        ] {
            let options = DesktopSurface::try_new("test", role)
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

    #[cfg(target_os = "linux")]
    #[test]
    fn dock_detached_and_edge_overlay_translate_options() {
        use gpui::{
            WindowKind,
            layer_shell::{Anchor, KeyboardInteractivity, Layer},
        };
        let dock = DesktopSurface::try_new(
            "org.babydragon.dock",
            DesktopRole::Dock {
                edge: Edge::Bottom,
                size: LogicalSize::try_new(640., 46.).unwrap(),
                reserve_space: true,
            },
        )
        .unwrap()
        .with_transparent(true)
        .with_margins(LayerMargins::try_new(0., 12., 8., 12.).unwrap())
        .with_exclusive_zone(54.)
        .unwrap()
        .options(None)
        .unwrap();
        assert_eq!(
            dock.window_background,
            WindowBackgroundAppearance::Transparent
        );
        let WindowKind::LayerShell(layer) = dock.kind else {
            panic!("expected layer");
        };
        assert_eq!(layer.layer, Layer::Top);
        assert_eq!(layer.anchor, Anchor::BOTTOM);
        assert_eq!(layer.exclusive_zone, Some(px(54.)));
        assert_eq!(layer.margin, Some((px(0.), px(12.), px(8.), px(12.))));

        let detached = DesktopSurface::try_new(
            "org.babydragon.popover",
            DesktopRole::Detached {
                edge: Edge::Bottom,
                offset: 120.,
                margin: 48.,
                size: LogicalSize::try_new(420., 300.).unwrap(),
            },
        )
        .unwrap()
        .with_keyboard(LayerKeyboard::Exclusive)
        .options(None)
        .unwrap();
        assert_eq!(
            detached.window_background,
            WindowBackgroundAppearance::Transparent
        );
        let WindowKind::LayerShell(layer) = detached.kind else {
            panic!("expected layer");
        };
        assert_eq!(layer.layer, Layer::Overlay);
        assert_eq!(layer.anchor, Anchor::LEFT | Anchor::BOTTOM);
        assert_eq!(layer.margin, Some((px(0.), px(0.), px(48.), px(120.))));
        assert_eq!(
            layer.keyboard_interactivity,
            KeyboardInteractivity::Exclusive
        );

        let osd = DesktopSurface::try_new(
            "org.babydragon.osd",
            DesktopRole::EdgeOverlay {
                edge: Edge::Bottom,
                margin: 64.,
                size: LogicalSize::try_new(300., 120.).unwrap(),
            },
        )
        .unwrap()
        .options(None)
        .unwrap();
        let WindowKind::LayerShell(layer) = osd.kind else {
            panic!("expected layer");
        };
        assert_eq!(layer.anchor, Anchor::BOTTOM);
        assert_eq!(layer.margin, Some((px(0.), px(0.), px(64.), px(0.))));
        assert_eq!(layer.keyboard_interactivity, KeyboardInteractivity::None);
    }
}
