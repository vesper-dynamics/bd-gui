//! Spacing scale, proportions, and density rhythm shared across Baby Dragon apps.

use gpui::{Pixels, px};
use std::sync::atomic::{AtomicU8, Ordering};

static ACTIVE_DENSITY: AtomicU8 = AtomicU8::new(0);

/// Logical spacing scale and minimum control target proportions.
#[derive(Debug, Clone, Copy)]
pub struct Space;

impl Space {
    /// Zero spacing (`0px`).
    pub const NONE: Pixels = px(0.);
    /// Hairline/micro gap (`2px`).
    pub const XXS: Pixels = px(2.);
    /// Tight inline gap (`4px`).
    pub const XS: Pixels = px(4.);
    /// Standard control-to-control gap (`8px`).
    pub const SM: Pixels = px(8.);
    /// Card/control horizontal inset (`12px`).
    pub const MD: Pixels = px(12.);
    /// Section and panel padding (`16px`).
    pub const LG: Pixels = px(16.);
    /// Generous sheet breathing room (`24px`).
    pub const XL: Pixels = px(24.);
    /// Major section separation (`32px`).
    pub const XXL: Pixels = px(32.);
    /// Minimum usable pointer/touch target height (`30px`) even in compact mode.
    pub const MIN_HIT_TARGET: Pixels = px(30.);

    /// Horizontal control padding for the active [`Density`].
    pub fn control_x() -> Pixels {
        active_density().control_padding_x()
    }

    /// Vertical control padding for the active [`Density`].
    pub fn control_y() -> Pixels {
        active_density().control_padding_y()
    }

    /// Standard control group gap for the active [`Density`].
    pub fn gap() -> Pixels {
        active_density().control_gap()
    }

    /// Section-to-section rhythm for the active [`Density`].
    pub fn section() -> Pixels {
        active_density().section_gap()
    }

    /// Panel/sheet inner margin for the active [`Density`].
    pub fn inset() -> Pixels {
        active_density().panel_inset()
    }
}

/// Interface spacing density shared across Baby Dragon applications.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Density {
    /// Balanced default spacing and comfortable pointer/touch targets.
    #[default]
    Comfortable,
    /// Tighter vertical rhythm for information-dense workspaces without squashing targets.
    Compact,
}

impl Density {
    /// Stable identifier for saved preferences.
    pub const fn id(self) -> &'static str {
        match self {
            Self::Comfortable => "comfortable",
            Self::Compact => "compact",
        }
    }

    /// Human-readable label for settings and reference pickers.
    pub const fn label(self) -> &'static str {
        match self {
            Self::Comfortable => "Comfortable",
            Self::Compact => "Compact",
        }
    }

    /// Standard control row height in logical pixels (always >= [`Space::MIN_HIT_TARGET`]).
    pub fn row_height(self) -> Pixels {
        match self {
            Self::Comfortable => px(36.),
            Self::Compact => px(30.),
        }
    }

    /// Standard horizontal padding for buttons and interactive rows.
    pub fn control_padding_x(self) -> Pixels {
        match self {
            Self::Comfortable => Space::MD,
            Self::Compact => px(10.),
        }
    }

    /// Standard vertical padding for buttons and list items.
    pub fn control_padding_y(self) -> Pixels {
        match self {
            Self::Comfortable => px(6.),
            Self::Compact => px(4.),
        }
    }

    /// Spacing between adjacent controls in a group.
    pub fn control_gap(self) -> Pixels {
        match self {
            Self::Comfortable => Space::SM,
            Self::Compact => px(6.),
        }
    }

    /// Vertical separation between content sections.
    pub fn section_gap(self) -> Pixels {
        match self {
            Self::Comfortable => Space::XL,
            Self::Compact => Space::LG,
        }
    }

    /// Outer padding inside sheets, panels, and popovers.
    pub fn panel_inset(self) -> Pixels {
        match self {
            Self::Comfortable => Space::LG,
            Self::Compact => Space::MD,
        }
    }
}

/// Active UI density currently used by shared controls.
pub fn active_density() -> Density {
    match ACTIVE_DENSITY.load(Ordering::Relaxed) {
        1 => Density::Compact,
        _ => Density::Comfortable,
    }
}

/// Set the active UI density for subsequent GPUI renders.
pub fn set_density(density: Density) {
    let code = match density {
        Density::Comfortable => 0,
        Density::Compact => 1,
    };
    ACTIVE_DENSITY.store(code, Ordering::Relaxed);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn compact_density_preserves_minimum_hit_target() {
        assert!(Density::Compact.row_height() >= Space::MIN_HIT_TARGET);
        assert!(Density::Comfortable.row_height() > Density::Compact.row_height());
        assert!(Density::Comfortable.section_gap() > Density::Compact.section_gap());
    }
}
