//! Monitor selection, logical display dimensions, scale factor, and change observation.

use super::surface::LogicalSize;
use gpui::{App, Bounds, Context, DisplayId, Pixels, Subscription, Window};

/// Logical geometry and identity of one connected display.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct DisplayInfo {
    /// Platform display identifier.
    pub id: DisplayId,
    /// Full display bounds in logical pixels.
    pub bounds: Bounds<Pixels>,
    /// Positive logical dimensions derived from `bounds`.
    pub logical_size: LogicalSize,
}

impl DisplayInfo {
    fn from_bounds(id: DisplayId, bounds: Bounds<Pixels>) -> Option<Self> {
        let width = f32::from(bounds.size.width).max(1.);
        let height = f32::from(bounds.size.height).max(1.);
        let logical_size = LogicalSize::new(width, height).ok()?;
        Some(Self {
            id,
            bounds,
            logical_size,
        })
    }

    /// Available logical dimensions after subtracting edge insets.
    pub fn available_size(self, top: f32, right: f32, bottom: f32, left: f32) -> LogicalSize {
        let w = (self.logical_size.width() - left.max(0.) - right.max(0.)).max(1.);
        let h = (self.logical_size.height() - top.max(0.) - bottom.max(0.)).max(1.);
        LogicalSize::new(w, h).unwrap_or(self.logical_size)
    }
}

/// All currently connected displays reported by the platform.
pub fn displays(cx: &App) -> Vec<DisplayInfo> {
    cx.displays()
        .into_iter()
        .filter_map(|display| DisplayInfo::from_bounds(display.id(), display.bounds()))
        .collect()
}

/// Primary display reported by the platform, if available.
pub fn primary_display(cx: &App) -> Option<DisplayInfo> {
    let display = cx.primary_display()?;
    DisplayInfo::from_bounds(display.id(), display.bounds())
}

/// Display currently hosting `window`, falling back to [`primary_display`].
pub fn window_display(window: &Window, cx: &App) -> Option<DisplayInfo> {
    let display = window.display(cx).or_else(|| cx.primary_display())?;
    DisplayInfo::from_bounds(display.id(), display.bounds())
}

/// Current HiDPI scale factor for `window` (e.g. `1.0`, `1.5`, `2.0`).
pub fn window_scale_factor(window: &Window) -> f32 {
    window.scale_factor()
}

/// Observe display, scale-factor, or window-bounds changes for `window`.
pub fn observe_display_changes<V: 'static>(
    window: &mut Window,
    cx: &mut Context<V>,
    on_change: impl Fn(&mut V, &mut Window, &mut Context<V>) + 'static,
) -> Subscription {
    cx.observe_window_bounds(window, on_change)
}

#[cfg(test)]
mod tests {
    use super::*;
    use gpui::{point, px, size};

    #[test]
    fn available_size_subtracts_insets_and_clamps_positive() {
        let info = DisplayInfo {
            id: DisplayId::from(1),
            bounds: Bounds {
                origin: point(px(0.), px(0.)),
                size: size(px(1920.), px(1080.)),
            },
            logical_size: LogicalSize::new(1920., 1080.).unwrap(),
        };
        let avail = info.available_size(44., 12., 0., 12.);
        assert_eq!(avail.width(), 1896.);
        assert_eq!(avail.height(), 1036.);

        let clamped = info.available_size(2000., 2000., 0., 0.);
        assert_eq!(clamped.width(), 1.);
        assert_eq!(clamped.height(), 1.);
    }
}
