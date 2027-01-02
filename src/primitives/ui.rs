//! Curated graphical composition primitives exposed by `bd-gui`.
//!
//! Applications compose their own interfaces through `bd-gui` rather than
//! depending on `gpui` or `gpui_platform` directly. Only the narrow set of
//! layout, event, focus, scroll, text, and media primitives needed for
//! application composition is exposed here.

/// Common traits for composing `bd-gui` elements and views.
pub mod prelude {
    pub use gpui::prelude::*;
}

pub use gpui::{
    Animation, AnimationExt, AnyElement, AnyView, AnyWindowHandle, App, AppContext, Application,
    AsyncApp, AsyncWindowContext, Axis, BackgroundExecutor, BorderStyle, Bounds, ClickEvent,
    ClipboardItem, Context, Corners, CursorStyle, Decorations, DismissEvent, Div, Edges, ElementId,
    Entity, EventEmitter, FocusHandle, Focusable, Font, FontFeatures, FontStyle, FontWeight,
    ForegroundExecutor, Global, HighlightStyle, Hsla, Image, ImageFormat, IntoElement,
    KeyDownEvent, KeyUpEvent, Keystroke, Modifiers, MouseButton, MouseDownEvent, MouseExitEvent,
    MouseMoveEvent, MouseUpEvent, ObjectFit, PaintQuad, PathBuilder, PathPromptOptions, Pixels,
    PlatformInput, Point, PromptLevel, QuitMode, Render, RenderImage, ResizeEdge, Result, Rgba,
    ScrollDelta, ScrollEvent, ScrollHandle, ScrollStrategy, ShapedLine, SharedString, Size,
    Stateful, StrikethroughStyle, Styled, StyledText, Subscription, Task, TextAlign, TextRun,
    TouchPhase, UnderlineStyle, UniformListScrollHandle, WeakEntity, Window,
    WindowBackgroundAppearance, WindowBounds, WindowControls, WindowHandle, WindowId, WindowKind,
    WindowOptions, canvas, deferred, div, ease_out_quint, fill, img, outline, point, px, relative,
    rgb, rgba, size, svg, transparent_black, uniform_list,
};

/// Accessibility role identifiers for custom interactive elements.
pub use gpui::Role as A11yRole;

/// Layer-shell types for desktop shell surfaces.
#[cfg(target_os = "linux")]
pub use gpui::layer_shell;
