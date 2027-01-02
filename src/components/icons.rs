//! Shared Material Symbols Rounded vector icons for Baby Dragon desktop apps.
//!
//! Icons are sourced from Google Material Symbols Rounded (Apache License 2.0;
//! see `assets/icons/material-symbols/LICENSE`) and embedded directly via
//! [`IconAssets`] so every app using [`crate::application`] renders crisp,
//! theme-tinted SVGs at any DPI without runtime asset path dependencies.
//! The few original Baby Dragon symbols live in `assets/icons/baby-dragon`.
use crate::theme::color;
use bd_theme::Role;
use gpui::{AssetSource, Div, ElementId, Result, SharedString, Stateful, prelude::*, px};
use std::borrow::Cow;

/// Built-in Material Symbols Rounded icons for Baby Dragon desktop applications.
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
    /// Application launcher grid.
    Apps,
    /// Calendar date view.
    Calendar,
    /// Power / shutdown control.
    Power,
    /// Bluetooth connectivity.
    Bluetooth,
    /// Battery level indicator.
    Battery,
    /// Vertical overflow menu.
    MoreVert,
    /// Lock screen / security.
    Lock,
    /// Media play.
    Play,
    /// Media pause.
    Pause,
    /// Grid layout view.
    GridView,
    /// List layout view.
    ViewList,
    /// Seek ten seconds backward.
    Replay10,
    /// Seek ten seconds forward.
    Forward10,
    /// Skip to previous track.
    SkipPrevious,
    /// Skip to next track.
    SkipNext,
    /// Shuffle playback order.
    Shuffle,
    /// Repeat queue or playlist.
    Repeat,
    /// Repeat single track.
    RepeatOne,
    /// Navigate up one level.
    ArrowUp,
    /// Create a new folder.
    NewFolder,
    /// Home directory.
    Home,
    /// Document / text file.
    Document,
    /// Downloads folder.
    Download,
    /// Image / pictures.
    Image,
    /// Music / audio.
    Music,
    /// Storage drive / root volume.
    HardDrive,
    /// Saved bookmark.
    Bookmark,
    /// Trash / delete.
    Trash,
    /// Right chevron indicating further choices.
    ChevronRight,
    /// Two panes side by side.
    SplitRight,
    /// Two panes stacked vertically.
    SplitDown,
    /// Light and dark appearance.
    Contrast,
    /// Display or screen.
    Monitor,
    /// Keyboard and shortcuts.
    Keyboard,
    /// Mouse and pointer.
    Mouse,
    /// Panel along the bottom edge.
    PanelBottom,
}

impl Icon {
    /// Complete list of built-in icons.
    pub const ALL: [Self; 63] = [
        Self::Menu,
        Self::Files,
        Self::PanelLeft,
        Self::PanelRight,
        Self::Git,
        Self::Review,
        Self::Preview,
        Self::Mic,
        Self::Settings,
        Self::Search,
        Self::Plus,
        Self::Minus,
        Self::Refresh,
        Self::Expand,
        Self::Focus,
        Self::Send,
        Self::Back,
        Self::Sparkle,
        Self::Check,
        Self::Close,
        Self::Minimize,
        Self::Maximize,
        Self::Bell,
        Self::Speaker,
        Self::SpeakerMuted,
        Self::Network,
        Self::Restore,
        Self::Apps,
        Self::Calendar,
        Self::Power,
        Self::Bluetooth,
        Self::Battery,
        Self::MoreVert,
        Self::Lock,
        Self::Play,
        Self::Pause,
        Self::GridView,
        Self::ViewList,
        Self::Replay10,
        Self::Forward10,
        Self::SkipPrevious,
        Self::SkipNext,
        Self::Shuffle,
        Self::Repeat,
        Self::RepeatOne,
        Self::ArrowUp,
        Self::NewFolder,
        Self::Home,
        Self::Document,
        Self::Download,
        Self::Image,
        Self::Music,
        Self::HardDrive,
        Self::Bookmark,
        Self::Trash,
        Self::ChevronRight,
        Self::SplitRight,
        Self::SplitDown,
        Self::Contrast,
        Self::Monitor,
        Self::Keyboard,
        Self::Mouse,
        Self::PanelBottom,
    ];

    /// Embedded GPUI asset path for this icon's Material Symbols Rounded SVG.
    pub const fn asset_path(self) -> &'static str {
        match self {
            Self::Menu => "icons/material-symbols/menu.svg",
            Self::Files => "icons/material-symbols/folder.svg",
            Self::PanelLeft => "icons/material-symbols/left_panel_open.svg",
            Self::PanelRight => "icons/material-symbols/right_panel_open.svg",
            Self::Git => "icons/material-symbols/fork_right.svg",
            Self::Review => "icons/material-symbols/fact_check.svg",
            Self::Preview => "icons/material-symbols/visibility.svg",
            Self::Mic => "icons/material-symbols/mic.svg",
            Self::Settings => "icons/material-symbols/settings.svg",
            Self::Search => "icons/material-symbols/search.svg",
            Self::Plus => "icons/material-symbols/add.svg",
            Self::Minus => "icons/material-symbols/remove.svg",
            Self::Refresh => "icons/material-symbols/refresh.svg",
            Self::Expand => "icons/material-symbols/open_in_full.svg",
            Self::Focus => "icons/material-symbols/fullscreen.svg",
            Self::Send => "icons/material-symbols/send.svg",
            Self::Back => "icons/material-symbols/arrow_back.svg",
            Self::Sparkle => "icons/material-symbols/auto_awesome.svg",
            Self::Check => "icons/material-symbols/check.svg",
            Self::Close => "icons/material-symbols/close.svg",
            Self::Minimize => "icons/material-symbols/minimize.svg",
            Self::Maximize => "icons/material-symbols/crop_square.svg",
            Self::Bell => "icons/material-symbols/notifications.svg",
            Self::Speaker => "icons/material-symbols/volume_up.svg",
            Self::SpeakerMuted => "icons/material-symbols/volume_off.svg",
            Self::Network => "icons/material-symbols/wifi.svg",
            Self::Restore => "icons/material-symbols/filter_none.svg",
            Self::Apps => "icons/material-symbols/apps.svg",
            Self::Calendar => "icons/material-symbols/calendar_today.svg",
            Self::Power => "icons/material-symbols/power_settings_new.svg",
            Self::Bluetooth => "icons/material-symbols/bluetooth.svg",
            Self::Battery => "icons/material-symbols/battery_5_bar.svg",
            Self::MoreVert => "icons/material-symbols/more_vert.svg",
            Self::Lock => "icons/material-symbols/lock.svg",
            Self::Play => "icons/material-symbols/play_arrow.svg",
            Self::Pause => "icons/material-symbols/pause.svg",
            Self::GridView => "icons/material-symbols/grid_view.svg",
            Self::ViewList => "icons/material-symbols/view_list.svg",
            Self::Replay10 => "icons/material-symbols/replay_10.svg",
            Self::Forward10 => "icons/material-symbols/forward_10.svg",
            Self::SkipPrevious => "icons/material-symbols/skip_previous.svg",
            Self::SkipNext => "icons/material-symbols/skip_next.svg",
            Self::Shuffle => "icons/material-symbols/shuffle.svg",
            Self::Repeat => "icons/material-symbols/repeat.svg",
            Self::RepeatOne => "icons/material-symbols/repeat_one.svg",
            Self::ArrowUp => "icons/material-symbols/arrow_upward.svg",
            Self::NewFolder => "icons/material-symbols/create_new_folder.svg",
            Self::Home => "icons/material-symbols/home.svg",
            Self::Document => "icons/material-symbols/description.svg",
            Self::Download => "icons/material-symbols/download.svg",
            Self::Image => "icons/material-symbols/image.svg",
            Self::Music => "icons/material-symbols/music_note.svg",
            Self::HardDrive => "icons/material-symbols/hard_drive.svg",
            Self::Bookmark => "icons/material-symbols/bookmark.svg",
            Self::Trash => "icons/material-symbols/delete.svg",
            Self::ChevronRight => "icons/material-symbols/chevron_right.svg",
            Self::SplitRight => "icons/baby-dragon/split_right.svg",
            Self::SplitDown => "icons/baby-dragon/split_down.svg",
            Self::Contrast => "icons/baby-dragon/contrast.svg",
            Self::Monitor => "icons/baby-dragon/monitor.svg",
            Self::Keyboard => "icons/baby-dragon/keyboard.svg",
            Self::Mouse => "icons/baby-dragon/mouse.svg",
            Self::PanelBottom => "icons/baby-dragon/panel_bottom.svg",
        }
    }

    /// Raw SVG bytes for this icon.
    pub const fn svg_bytes(self) -> &'static [u8] {
        match self {
            Self::Menu => include_bytes!("../../assets/icons/material-symbols/menu.svg"),
            Self::Files => include_bytes!("../../assets/icons/material-symbols/folder.svg"),
            Self::PanelLeft => {
                include_bytes!("../../assets/icons/material-symbols/left_panel_open.svg")
            }
            Self::PanelRight => {
                include_bytes!("../../assets/icons/material-symbols/right_panel_open.svg")
            }
            Self::Git => include_bytes!("../../assets/icons/material-symbols/fork_right.svg"),
            Self::Review => include_bytes!("../../assets/icons/material-symbols/fact_check.svg"),
            Self::Preview => include_bytes!("../../assets/icons/material-symbols/visibility.svg"),
            Self::Mic => include_bytes!("../../assets/icons/material-symbols/mic.svg"),
            Self::Settings => include_bytes!("../../assets/icons/material-symbols/settings.svg"),
            Self::Search => include_bytes!("../../assets/icons/material-symbols/search.svg"),
            Self::Plus => include_bytes!("../../assets/icons/material-symbols/add.svg"),
            Self::Minus => include_bytes!("../../assets/icons/material-symbols/remove.svg"),
            Self::Refresh => include_bytes!("../../assets/icons/material-symbols/refresh.svg"),
            Self::Expand => include_bytes!("../../assets/icons/material-symbols/open_in_full.svg"),
            Self::Focus => include_bytes!("../../assets/icons/material-symbols/fullscreen.svg"),
            Self::Send => include_bytes!("../../assets/icons/material-symbols/send.svg"),
            Self::Back => include_bytes!("../../assets/icons/material-symbols/arrow_back.svg"),
            Self::Sparkle => include_bytes!("../../assets/icons/material-symbols/auto_awesome.svg"),
            Self::Check => include_bytes!("../../assets/icons/material-symbols/check.svg"),
            Self::Close => include_bytes!("../../assets/icons/material-symbols/close.svg"),
            Self::Minimize => include_bytes!("../../assets/icons/material-symbols/minimize.svg"),
            Self::Maximize => include_bytes!("../../assets/icons/material-symbols/crop_square.svg"),
            Self::Bell => include_bytes!("../../assets/icons/material-symbols/notifications.svg"),
            Self::Speaker => include_bytes!("../../assets/icons/material-symbols/volume_up.svg"),
            Self::SpeakerMuted => {
                include_bytes!("../../assets/icons/material-symbols/volume_off.svg")
            }
            Self::Network => include_bytes!("../../assets/icons/material-symbols/wifi.svg"),
            Self::Restore => include_bytes!("../../assets/icons/material-symbols/filter_none.svg"),
            Self::Apps => include_bytes!("../../assets/icons/material-symbols/apps.svg"),
            Self::Calendar => {
                include_bytes!("../../assets/icons/material-symbols/calendar_today.svg")
            }
            Self::Power => {
                include_bytes!("../../assets/icons/material-symbols/power_settings_new.svg")
            }
            Self::Bluetooth => include_bytes!("../../assets/icons/material-symbols/bluetooth.svg"),
            Self::Battery => {
                include_bytes!("../../assets/icons/material-symbols/battery_5_bar.svg")
            }
            Self::MoreVert => include_bytes!("../../assets/icons/material-symbols/more_vert.svg"),
            Self::Lock => include_bytes!("../../assets/icons/material-symbols/lock.svg"),
            Self::Play => include_bytes!("../../assets/icons/material-symbols/play_arrow.svg"),
            Self::Pause => include_bytes!("../../assets/icons/material-symbols/pause.svg"),
            Self::GridView => include_bytes!("../../assets/icons/material-symbols/grid_view.svg"),
            Self::ViewList => include_bytes!("../../assets/icons/material-symbols/view_list.svg"),
            Self::Replay10 => include_bytes!("../../assets/icons/material-symbols/replay_10.svg"),
            Self::Forward10 => include_bytes!("../../assets/icons/material-symbols/forward_10.svg"),
            Self::SkipPrevious => {
                include_bytes!("../../assets/icons/material-symbols/skip_previous.svg")
            }
            Self::SkipNext => include_bytes!("../../assets/icons/material-symbols/skip_next.svg"),
            Self::Shuffle => include_bytes!("../../assets/icons/material-symbols/shuffle.svg"),
            Self::Repeat => include_bytes!("../../assets/icons/material-symbols/repeat.svg"),
            Self::RepeatOne => include_bytes!("../../assets/icons/material-symbols/repeat_one.svg"),
            Self::ArrowUp => include_bytes!("../../assets/icons/material-symbols/arrow_upward.svg"),
            Self::NewFolder => {
                include_bytes!("../../assets/icons/material-symbols/create_new_folder.svg")
            }
            Self::Home => include_bytes!("../../assets/icons/material-symbols/home.svg"),
            Self::Document => include_bytes!("../../assets/icons/material-symbols/description.svg"),
            Self::Download => include_bytes!("../../assets/icons/material-symbols/download.svg"),
            Self::Image => include_bytes!("../../assets/icons/material-symbols/image.svg"),
            Self::Music => include_bytes!("../../assets/icons/material-symbols/music_note.svg"),
            Self::HardDrive => include_bytes!("../../assets/icons/material-symbols/hard_drive.svg"),
            Self::Bookmark => include_bytes!("../../assets/icons/material-symbols/bookmark.svg"),
            Self::Trash => include_bytes!("../../assets/icons/material-symbols/delete.svg"),
            Self::ChevronRight => {
                include_bytes!("../../assets/icons/material-symbols/chevron_right.svg")
            }
            Self::SplitRight => include_bytes!("../../assets/icons/baby-dragon/split_right.svg"),
            Self::SplitDown => include_bytes!("../../assets/icons/baby-dragon/split_down.svg"),
            Self::Contrast => include_bytes!("../../assets/icons/baby-dragon/contrast.svg"),
            Self::Monitor => include_bytes!("../../assets/icons/baby-dragon/monitor.svg"),
            Self::Keyboard => include_bytes!("../../assets/icons/baby-dragon/keyboard.svg"),
            Self::Mouse => include_bytes!("../../assets/icons/baby-dragon/mouse.svg"),
            Self::PanelBottom => include_bytes!("../../assets/icons/baby-dragon/panel_bottom.svg"),
        }
    }

    fn svg_bytes_for_path(path: &str) -> Option<&'static [u8]> {
        Self::ALL
            .into_iter()
            .find(|icon| icon.asset_path() == path)
            .map(Self::svg_bytes)
    }
}

/// Embedded GPUI [`AssetSource`] serving Material Symbols Rounded SVGs.
#[derive(Debug, Clone, Copy, Default)]
pub struct IconAssets;

impl AssetSource for IconAssets {
    fn load(&self, path: &str) -> Result<Option<Cow<'static, [u8]>>> {
        Ok(Icon::svg_bytes_for_path(path).map(Cow::Borrowed))
    }

    fn list(&self, path: &str) -> Result<Vec<SharedString>> {
        let folder = path.trim_end_matches('/');
        Ok(Icon::ALL
            .into_iter()
            .map(Icon::asset_path)
            .filter(|asset| {
                folder.is_empty()
                    || asset
                        .strip_prefix(folder)
                        .is_some_and(|rest| rest.starts_with('/'))
            })
            .map(SharedString::from)
            .collect())
    }
}

/// Render a Material Symbols Rounded [`Icon`] at `size_px` using `role`.
pub fn icon_view(icon: Icon, size_px: f32, role: Role) -> impl IntoElement {
    gpui::svg()
        .path(icon.asset_path())
        .size(px(size_px))
        .flex_none()
        .text_color(color(role))
}

/// Compact accessible icon button with hover tooltip and active selection state.
pub fn icon_button(
    id: impl Into<ElementId>,
    icon: Icon,
    hint: &'static str,
    selected: bool,
) -> Stateful<Div> {
    let role = if selected { Role::Accent } else { Role::Muted };
    crate::controls::tool(id, hint, selected, icon_view(icon, 18., role))
}
