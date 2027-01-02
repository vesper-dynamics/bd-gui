//! Layout, drawing, text, images, input, focus, scrolling, and dragging primitives.
//!
//! Exposes the curated GPUI composition surface (`ui` and `prelude`),
//! adaptable layout helpers (`layout`), custom drawing helpers (`drawing`),
//! pointer/keyboard/direct-manipulation helpers (`input`), focus continuity and
//! accessibility helpers (`focus`), trigger geometry (`anchor`), tracked scrolling (`scroll`), typed local
//! drag-and-drop (`drag`), bounded grapheme-aware text editing state
//! (`text_model`), and renderer-neutral interaction models from `bd-ui`.

pub(crate) mod a11y_text;
pub(crate) mod actions;
pub(crate) mod anchor;
pub mod drag;
pub(crate) mod drawing;
pub(crate) mod focus;
pub(crate) mod input;
pub(crate) mod layout;
pub(crate) mod scroll;
pub(crate) mod text_model;
pub mod ui;

pub use actions::{ActionAvailability, action_button, keyboard_group};
pub use anchor::AnchorBounds;
pub use bd_ui::{Choice, Focus, Tree, command, model};
pub use drawing::{graphic_image, icon_glyph, paint_rounded_rect, paint_rule};
pub use focus::{FocusDirection, FocusReturn, focus_ring, focusable_region};
pub use gpui::Axis;
pub use input::{
    DRAG_THRESHOLD_PX, DragThreshold, LinearTrack, has_primary_modifier, is_activate_key,
    is_escape, tab_direction, wheel_step,
};
pub use layout::{SizeClass, center, clipped, col, region, row, spacer, split_proportion};
pub use scroll::{ScrollAxis, ScrollPosition, scroll_area, scroll_to_y};
pub use text_model::{TextBuffer, TextError};
pub use ui::prelude;
