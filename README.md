# bd-gui

Shared GPUI desktop component, icon, layout, overlay, and theming system for native Baby Dragon applications.

**Status:** `0.5.0-dev` · Linux (Wayland & X11) · `#![forbid(unsafe_code)]` · `#![deny(missing_docs)]`

## Modules & Component Catalog

| Module | Exports | Purpose |
| --- | --- | --- |
| `theme` | `DesktopTheme::{Vesper, Obsidian, Dawn}`, `Palette`, `TypeScale`, `color`, `canvas_bg` | Curated desktop palettes mapped from `bd-theme::Role`, diff highlight backgrounds, and typography scale |
| `icons` | `Icon` (23 icons), `icon_view`, `icon_button` | Crisp procedural 16×16 vector icons drawn via GPUI `PathBuilder` (zero external SVG assets) |
| `controls` | `button`, `button_variant` (`ButtonVariant`), `pill`, `segmented_track`, `tool`, `card`, `badge`, `status_badge`, `kbd`, `list_row`, `toggle_row`, `select_button`, `banner`, `progress_bar`, `section_label`, `row`, `col` | Reusable interactive controls, form switches, keycaps, badges, and progress indicators |
| `layout` | `titlebar_shell`, `drag_spacer`, `activity_rail`, `pane_header`, `splitter_v`, `splitter_h`, `divider_v`, `divider_h`, `empty_state`, `resize_grips`, `panel_widths` | Window chrome, compositor-safe drag spacers, responsive side-panel clamping, and splitters |
| `overlay` | `modal_backdrop`, `modal_card` | Centered modal dialog cards with translucent occluding scrims |
| root | `application`, `window_options`, `client_window` | Native Linux Wayland/X11 GPUI bootstrap |

## Build & verify

Place `bd-theme` beside this checkout and run `./scripts/check` with Rust 1.100.1. The primary consumer is [Synweft](../synweft/README.md).

## Boundary

Call `application()` on the main thread and await GPUI's window creation task. The host owns routing, focus, control actions, and shutdown. [GPUI](https://github.com/zed-industries/gpui) is pre-1.0 (Apache-2.0) and pinned alongside `gpui_platform` at `0.3.0`.
