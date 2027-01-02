//! Drawing primitives: shapes, rules, text, images, vector icons, and custom canvases.

use crate::components::icons::Icon;
use gpui::{
    BorderStyle, Bounds, Hsla, ImageSource, Img, ObjectFit, Pixels, Point, Styled, StyledImage,
    Svg, Window, fill, img, outline, size, svg,
};

pub use gpui::{
    Font, FontFeatures, FontStyle, FontWeight, HighlightStyle, Image, ImageFormat, PaintQuad,
    PathBuilder, RenderImage, ShapedLine, StyledText, TextAlign, TextRun, canvas,
};

/// Paint a rounded rectangle with an optional `1px` border on a custom `canvas`.
pub fn paint_rounded_rect(
    window: &mut Window,
    bounds: Bounds<Pixels>,
    radius: Pixels,
    background: Hsla,
    border: Option<Hsla>,
) {
    window.paint_quad(fill(bounds, background).corner_radii(radius));
    if let Some(border_color) = border {
        window.paint_quad(outline(bounds, border_color, BorderStyle::Solid).corner_radii(radius));
    }
}

/// Paint a crisp horizontal or vertical divider/rule line on a custom `canvas`.
pub fn paint_rule(
    window: &mut Window,
    origin: Point<Pixels>,
    length: Pixels,
    horizontal: bool,
    thickness: Pixels,
    color: Hsla,
) {
    let extent = if horizontal {
        size(length, thickness)
    } else {
        size(thickness, length)
    };
    window.paint_quad(fill(
        Bounds {
            origin,
            size: extent,
        },
        color,
    ));
}

/// Render a shared Material Symbol vector icon at an explicit logical size and tint color,
/// without adding button chrome.
pub fn icon_glyph(icon: Icon, extent: Pixels, tint: Hsla) -> Svg {
    svg()
        .path(icon.asset_path())
        .size(extent)
        .flex_none()
        .text_color(tint)
}

/// Render an image primitive with explicit [`ObjectFit`] scaling.
pub fn graphic_image(source: impl Into<ImageSource>, fit: ObjectFit) -> Img {
    img(source).object_fit(fit)
}
