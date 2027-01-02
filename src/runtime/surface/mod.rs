//! Validated app-window and desktop-layer requests. No compositor policy or
//! privileged system services live here; only the host opens these surfaces.

use gpui::{App, Bounds, DisplayId, WindowBounds, WindowOptions, px, size};

/// Positive logical dimensions, independent of monitor pixel density.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct LogicalSize {
    width: f32,
    height: f32,
}

impl LogicalSize {
    /// Reject dimensions outside 1..=32768 logical pixels, including non-finite values.
    pub fn try_new(width: f32, height: f32) -> Result<Self, SurfaceError> {
        if [width, height].into_iter().all(positive) {
            Ok(Self { width, height })
        } else {
            Err(SurfaceError::InvalidDimensions)
        }
    }

    /// Width in logical pixels.
    pub const fn width(self) -> f32 {
        self.width
    }

    /// Height in logical pixels.
    pub const fn height(self) -> f32 {
        self.height
    }
}

/// Validation failure before any native window is requested.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SurfaceError {
    /// Dimensions must be finite and positive, and the minimum must fit the initial size.
    InvalidDimensions,
    /// Identifier must contain only ASCII letters, digits, dots, underscores or hyphens.
    InvalidIdentifier,
    /// Desktop layer windows require Linux/Wayland support.
    UnsupportedPlatform,
}

impl std::fmt::Display for SurfaceError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::InvalidDimensions => f.write_str("invalid logical surface dimensions"),
            Self::InvalidIdentifier => f.write_str("invalid application ID or layer namespace"),
            Self::UnsupportedPlatform => f.write_str("desktop layers require Linux Wayland"),
        }
    }
}
impl std::error::Error for SurfaceError {}

fn positive(value: f32) -> bool {
    value.is_finite() && (1.0..=32_768.0).contains(&value)
}

fn validate_identifier(value: &str) -> Result<(), SurfaceError> {
    if !value.is_empty()
        && value.len() <= 255
        && value
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'.' | b'_' | b'-'))
    {
        Ok(())
    } else {
        Err(SurfaceError::InvalidIdentifier)
    }
}

/// App window frame policy. A compositor can negotiate a different decoration.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FrameStyle {
    /// Use native decoration defaults.
    Native,
    /// Request client decoration where supported. Check the actual window before drawing grips.
    Client,
}

/// A named, resizable, compositor-placed application window.
#[derive(Debug, Clone, PartialEq)]
pub struct AppWindowSpec {
    app_id: String,
    title: Option<String>,
    initial: LogicalSize,
    minimum: LogicalSize,
    frame: FrameStyle,
    transparent: bool,
    fullscreen: bool,
    display: Option<DisplayId>,
    resizable: bool,
}

impl AppWindowSpec {
    /// Validate a window request; the minimum cannot exceed the initial size.
    pub fn try_new(
        app_id: impl Into<String>,
        initial: LogicalSize,
        minimum: LogicalSize,
        frame: FrameStyle,
    ) -> Result<Self, SurfaceError> {
        let app_id = app_id.into();
        validate_identifier(&app_id)?;
        if minimum.width > initial.width || minimum.height > initial.height {
            return Err(SurfaceError::InvalidDimensions);
        }
        Ok(Self {
            app_id,
            title: None,
            initial,
            minimum,
            frame,
            transparent: false,
            fullscreen: false,
            display: None,
            resizable: true,
        })
    }

    /// Standard app dimensions (1240×760, minimum 480×400), with requested client frame.
    pub fn standard(app_id: impl Into<String>) -> Result<Self, SurfaceError> {
        Self::try_new(
            app_id,
            LogicalSize::try_new(1240., 760.)?,
            LogicalSize::try_new(480., 400.)?,
            FrameStyle::Client,
        )
    }

    /// Set the initial window title applied when opened via [`crate::runtime::open_window`].
    pub fn with_title(mut self, title: impl Into<String>) -> Self {
        self.title = Some(title.into());
        self
    }

    /// Configured window title, if any.
    pub fn title(&self) -> Option<&str> {
        self.title.as_deref()
    }

    /// Name for diagnostics: the title, or the application ID without one.
    pub(crate) fn label(&self) -> &str {
        self.title.as_deref().unwrap_or(&self.app_id)
    }

    /// Request a transparent window background on Linux for client-decorated rounded frames.
    pub const fn with_transparent(mut self, transparent: bool) -> Self {
        self.transparent = transparent;
        self
    }

    /// Request fullscreen initial bounds.
    pub const fn with_fullscreen(mut self, fullscreen: bool) -> Self {
        self.fullscreen = fullscreen;
        self
    }

    /// Target a specific display when opening this window.
    pub const fn with_display(mut self, display: DisplayId) -> Self {
        self.display = Some(display);
        self
    }

    /// Control whether the window can be resized by the user.
    pub const fn with_resizable(mut self, resizable: bool) -> Self {
        self.resizable = resizable;
        self
    }

    /// Build native options without opening or focusing any window.
    pub fn options(&self, cx: &App) -> WindowOptions {
        let bounds = Bounds::centered(
            self.display,
            size(px(self.initial.width), px(self.initial.height)),
            cx,
        );
        let window_bounds = if self.fullscreen {
            WindowBounds::Fullscreen(bounds)
        } else {
            WindowBounds::Windowed(bounds)
        };
        let mut options = WindowOptions {
            app_id: Some(self.app_id.clone()),
            display_id: self.display,
            window_bounds: Some(window_bounds),
            window_min_size: Some(size(px(self.minimum.width), px(self.minimum.height))),
            is_resizable: self.resizable,
            ..Default::default()
        };
        #[cfg(target_os = "linux")]
        if self.frame == FrameStyle::Client {
            options.window_decorations = Some(gpui::WindowDecorations::Client);
        }
        #[cfg(target_os = "linux")]
        if self.transparent {
            options.window_background = gpui::WindowBackgroundAppearance::Transparent;
        }
        options
    }
}

mod desktop;
mod popup;
pub use desktop::{Corner, DesktopRole, DesktopSurface, Edge, LayerKeyboard, LayerMargins};
pub use popup::{PopupDirection, PopupInput, popup_options};

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rejects_bad_dimensions_and_ids() {
        for bad in [0., -1., f32::NAN, f32::INFINITY] {
            assert_eq!(
                LogicalSize::try_new(bad, 20.),
                Err(SurfaceError::InvalidDimensions)
            );
            assert_eq!(
                DesktopSurface::try_new(
                    "test",
                    DesktopRole::Panel {
                        edge: Edge::Top,
                        thickness: bad,
                        reserve_space: true
                    }
                ),
                Err(SurfaceError::InvalidDimensions)
            );
        }
        assert_eq!(
            AppWindowSpec::standard(""),
            Err(SurfaceError::InvalidIdentifier)
        );
        assert_eq!(
            AppWindowSpec::standard("bad/name"),
            Err(SurfaceError::InvalidIdentifier)
        );
        assert_eq!(
            AppWindowSpec::try_new(
                "org.babydragon.test",
                LogicalSize::try_new(100., 100.).unwrap(),
                LogicalSize::try_new(200., 100.).unwrap(),
                FrameStyle::Native
            ),
            Err(SurfaceError::InvalidDimensions)
        );
    }
}
