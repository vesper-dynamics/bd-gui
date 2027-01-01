//! Layout, drawing, text, images, input, and focus primitives.
//!
//! Exposes the curated GPUI composition surface (`ui` and `prelude`),
//! deliberate action binding and keyboard traversal (`actions`), typed local
//! drag-and-drop (`drag`), bounded grapheme-aware text editing state
//! (`text_model`), and renderer-neutral interaction models from `bd-ui`.

pub(crate) mod a11y_text;
pub mod actions;
pub mod drag;
pub mod text_model;
pub mod ui;

pub use actions::{ActionAvailability, action_button, keyboard_group};
pub use bd_ui::{Choice, Focus, Tree, command, model};
pub use text_model::{TextBuffer, TextError};
pub use ui::prelude;
