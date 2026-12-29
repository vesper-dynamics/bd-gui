//! Crisp procedural 16×16 vector icons drawn via GPUI `PathBuilder`.
//!
//! Zero external SVG files or icon fonts required; every icon scales cleanly on
//! HiDPI displays and honors semantic `bd-theme::Role` colors.
use crate::theme::color;
use bd_theme::Role;
use gpui::{Div, Stateful, canvas, point, prelude::*, px};

/// Built-in vector icons for Baby Dragon desktop applications.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Icon {
    /// Hamburger menu / palette.
    Menu,
    /// Workspace files / folder explorer.
    Files,
    /// Left sidebar toggle.
    PanelLeft,
    /// Right sidebar toggle.
    PanelRight,
    /// Git branch / version control.
    Git,
    /// Diff / review checkmark document.
    Review,
    /// Markdown preview eye.
    Preview,
    /// Voice microphone.
    Mic,
    /// Settings gear.
    Settings,
    /// Search magnifier.
    Search,
    /// Plus / add / stage.
    Plus,
    /// Minus / remove / unstage.
    Minus,
    /// Refresh / reload loop.
    Refresh,
    /// Expand / enlarge panel.
    Expand,
    /// Focus / zen mode.
    Focus,
    /// Send / submit arrow.
    Send,
    /// Back arrow.
    Back,
    /// Sparkle / AI assistant indicator.
    Sparkle,
    /// Checkmark / confirmed.
    Check,
    /// Close / dismiss cross.
    Close,
    /// Window minimize.
    Minimize,
    /// Window maximize.
    Maximize,
    /// Notification bell.
    Bell,
    /// Speaker / sound output.
    Speaker,
    /// Muted sound output.
    SpeakerMuted,
    /// Network connection.
    Network,
    /// Window restore.
    Restore,
}

impl Icon {
    /// Polylines in a normalized 16×16 logical coordinate box.
    pub(crate) fn strokes(self) -> &'static [&'static [u8]] {
        const BOX: &[u8] = &[1, 2, 15, 2, 15, 14, 1, 14, 1, 2];
        match self {
            Self::Menu => &[&[2, 4, 14, 4], &[2, 8, 14, 8], &[2, 12, 14, 12]],
            Self::Files => &[&[2, 13, 2, 3, 6, 3, 8, 5, 14, 5, 14, 13, 2, 13]],
            Self::PanelLeft => &[BOX, &[6, 2, 6, 14]],
            Self::PanelRight => &[BOX, &[10, 2, 10, 14]],
            Self::Git => &[
                &[4, 3, 4, 13],
                &[4, 10, 12, 6, 12, 3],
                &[2, 1, 6, 1, 6, 4, 2, 4, 2, 1],
                &[10, 1, 14, 1, 14, 4, 10, 4, 10, 1],
                &[2, 12, 6, 12, 6, 15, 2, 15, 2, 12],
            ],
            Self::Review => &[
                &[2, 2, 13, 2, 13, 6],
                &[2, 2, 2, 14, 8, 14],
                &[5, 6, 9, 6],
                &[7, 10, 10, 13, 15, 7],
            ],
            Self::Preview => &[
                &[1, 8, 5, 4, 11, 4, 15, 8, 11, 12, 5, 12, 1, 8],
                &[7, 7, 9, 7, 9, 9, 7, 9, 7, 7],
            ],
            Self::Mic => &[
                &[6, 2, 10, 2, 10, 9, 6, 9, 6, 2],
                &[4, 8, 4, 10, 6, 12, 10, 12, 12, 10, 12, 8],
                &[8, 12, 8, 15],
                &[5, 15, 11, 15],
            ],
            Self::Settings => &[
                &[6, 3, 10, 3, 13, 6, 13, 10, 10, 13, 6, 13, 3, 10, 3, 6, 6, 3],
                &[7, 7, 9, 7, 9, 9, 7, 9, 7, 7],
            ],
            Self::Search => &[
                &[3, 7, 5, 3, 9, 3, 11, 7, 9, 11, 5, 11, 3, 7],
                &[10, 10, 14, 14],
            ],
            Self::Plus => &[&[2, 8, 14, 8], &[8, 2, 8, 14]],
            Self::Minus => &[&[3, 8, 13, 8]],
            Self::Refresh => &[
                &[13, 6, 11, 3, 6, 3, 3, 6, 3, 10, 6, 13, 11, 13, 13, 10],
                &[10, 6, 13, 6, 13, 3],
            ],
            Self::Expand => &[
                &[2, 8, 2, 14, 8, 14],
                &[8, 2, 14, 2, 14, 8],
                &[2, 14, 14, 2],
            ],
            Self::Focus => &[
                &[1, 5, 5, 5, 5, 1],
                &[11, 1, 11, 5, 15, 5],
                &[15, 11, 11, 11, 11, 15],
                &[5, 15, 5, 11, 1, 11],
            ],
            Self::Send => &[&[2, 8, 8, 2, 14, 8], &[8, 2, 8, 15]],
            Self::Back => &[&[7, 2, 1, 8, 7, 14], &[1, 8, 15, 8]],
            Self::Sparkle => &[&[8, 1, 10, 6, 15, 8, 10, 10, 8, 15, 6, 10, 1, 8, 6, 6, 8, 1]],
            Self::Check => &[&[2, 8, 6, 12, 14, 4]],
            Self::Close => &[&[3, 3, 13, 13], &[13, 3, 3, 13]],
            Self::Minimize => &[&[3, 9, 13, 9]],
            Self::Maximize => &[&[3, 3, 13, 3, 13, 13, 3, 13, 3, 3]],
            Self::Bell => &[
                &[
                    3, 11, 4, 9, 4, 6, 5, 4, 8, 2, 11, 4, 12, 6, 12, 9, 13, 11, 3, 11,
                ],
                &[6, 13, 8, 15, 10, 13],
            ],
            Self::Speaker => &[
                &[2, 6, 5, 6, 9, 3, 9, 13, 5, 10, 2, 10, 2, 6],
                &[11, 5, 13, 8, 11, 11],
                &[13, 3, 15, 8, 13, 13],
            ],
            Self::SpeakerMuted => &[
                &[2, 6, 5, 6, 9, 3, 9, 13, 5, 10, 2, 10, 2, 6],
                &[11, 6, 15, 10],
                &[15, 6, 11, 10],
            ],
            Self::Network => &[
                &[1, 5, 4, 3, 8, 2, 12, 3, 15, 5],
                &[4, 8, 8, 6, 12, 8],
                &[6, 11, 8, 10, 10, 11],
                &[8, 13, 8, 14],
            ],
            Self::Restore => &[
                &[2, 5, 11, 5, 11, 14, 2, 14, 2, 5],
                &[5, 5, 5, 2, 14, 2, 14, 11, 11, 11],
            ],
        }
    }
}

/// Render a standalone procedural vector [`Icon`] at `size_px` using `role`.
pub fn icon_view(icon: Icon, size_px: f32, role: Role) -> impl IntoElement {
    let strokes = icon.strokes();
    let scale = size_px / 16.0;
    let stroke_w = (1.35 * scale).max(1.0);
    canvas(
        |_, _, _| (),
        move |bounds, _, window, _| {
            for line in strokes {
                let mut path = gpui::PathBuilder::stroke(px(stroke_w));
                for (i, pair) in line.as_chunks::<2>().0.iter().enumerate() {
                    let at = bounds.origin
                        + point(px(pair[0] as f32 * scale), px(pair[1] as f32 * scale));
                    if i == 0 {
                        path.move_to(at);
                    } else {
                        path.line_to(at);
                    }
                }
                if let Ok(built) = path.build() {
                    window.paint_path(built, color(role));
                }
            }
        },
    )
    .size(px(size_px))
}

/// Compact accessible icon button with hover tooltip and active selection state.
pub fn icon_button(
    id: &'static str,
    icon: Icon,
    hint: &'static str,
    selected: bool,
) -> Stateful<Div> {
    let role = if selected { Role::Accent } else { Role::Muted };
    crate::controls::tool(id, hint, selected, icon_view(icon, 16., role))
}
