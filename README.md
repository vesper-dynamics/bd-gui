# bd-gui

<img align="right" src="assets/repo-mark.svg" alt="bd-gui repository mark: layered graphical windows and pointer" width="96" height="96">

A native desktop component library for Baby Dragon: GPUI controls, icons, layouts, overlays, text entry, accessibility and live shared themes.

[Build & run](#build--verify) · [Checks](scripts/check) · [Development checkpoint](HANDOFF.md) · [Baby Dragon](https://github.com/vesper-dynamics/baby-dragon)

**Status:** `0.5.0-dev` · Active development · Linux (Wayland & X11) · `#![forbid(unsafe_code)]` · `#![deny(missing_docs)]`

![Actual bd-gui native Interaction gallery showing settings draft, tree, drag-and-drop sample and a million-row virtual table](assets/screenshots/main.png)

*Actual native gallery, Vesper theme, showing the typed action registry, synthetic tree and virtualized one-million-row table. No host files are read by the demo.*

[Buttons, badges, forms and controls](assets/screenshots/controls.png) · [Gallery source](examples/gallery.rs) · [Terminal reference gallery](https://github.com/vesper-dynamics/bd-showcase)

## Quick try

With Rust 1.100.1 and the Baby Dragon sibling checkouts available:

```sh
cargo run --locked --features document --example gallery
```

The gallery is also exposed by [bd-showcase](https://github.com/vesper-dynamics/bd-showcase)'s `./scripts/gui`. Try the animated work surface with `cargo run --release --locked --example surface_gallery`. Edit the title, scroll the content, and open or close the inspector using its edge toggle. Try the expandable activity island with `cargo run --release --locked --example island_gallery`. All examples are synthetic. See the [Baby Dragon integration map](https://github.com/vesper-dynamics/baby-dragon) for checkout layout.

## Foundation checkpoint

New applications should start from [the foundation contract](docs/foundation.md): typed window and Wayland desktop surface requests, native popups, deliberate action binding and keyboard traversal, bounded single-line native text entry, and stable semantic theme IDs. The GUI stays independent of domain state, compositor and system services.

## Modules & Component Catalog

| Module | Exports | Purpose |
| --- | --- | --- |
| `theme` | `DesktopTheme::{ALL, from_id, label, next}`, `Palette`, `TypeScale`, `color`, `canvas_bg` | Curated desktop palettes mapped from `bd-theme::Role`, diff highlight backgrounds, and typography scale |
| `icons` | `Icon` (23 icons), `icon_view`, `icon_button` | Crisp procedural 16×16 vector icons drawn via GPUI `PathBuilder` (zero external SVG assets) |
| `controls` | `button`, `button_variant` (`ButtonVariant`), `pill`, `segmented_track`, `tool`, `card`, `badge`, `status_badge`, `kbd`, `list_row`, `toggle_row`, `select_button`, `banner`, `progress_bar`, `section_label`, `row`, `col` | Reusable interactive controls, form switches, keycaps, badges, and progress indicators |
| `layout` | `titlebar_shell`, `drag_spacer`, `activity_rail`, `pane_header`, `splitter_v`, `splitter_h`, `divider_v`, `divider_h`, `empty_state`, `resize_grips`, `panel_widths` | Window chrome, compositor-safe drag spacers, responsive side-panel clamping, and splitters |
| `overlay` | `modal_backdrop`, `modal_card` | Centered modal dialog cards with translucent occluding scrims |
| `surface` | `AppWindowSpec`, `DesktopSurface`, `DesktopRole`, `popup_options` | Validated ordinary windows, layer-shell and native parent-relative popups |
| `work_surface` | `WorkSurface`, `SurfaceSide` | Continuous content with an animated, collapsible contextual side region |
| `island` | `Island`, `IslandAnchor`, `IslandState` | Compact, expanded and dismissed activity presentations with anchored motion |
| `actions` | `action_button`, `ActionAvailability`, `keyboard_group` | Deliberate actions, focus and traversal without implicit effects |
| `text_model`, `text_field` | `TextBuffer`, `TextField` | Bounded grapheme-aware native single-line text input, selection and composition |
| root | `application`, `window_options`, `client_window` | Native Linux Wayland/X11 GPUI bootstrap |

## Build & verify

Place `bd-theme` beside this checkout and run `./scripts/check` with Rust 1.100.1. Consumers include [Edit](https://github.com/vesper-dynamics/bd-edit/blob/main/README.md) and [MP3 Diags](https://github.com/vesper-dynamics/bd-mp3diags/blob/main/README.md). Run `cargo run --locked --example gallery` or `cargo run --locked --example desktop_surface` to try the shared components.

## Boundary

Call `application()` on the main thread and await GPUI's window creation task. The host owns routing, focus, control actions, and shutdown. [GPUI](https://github.com/zed-industries/gpui) is pre-1.0 (Apache-2.0) and pinned alongside `gpui_platform` at `0.3.0`.

## Appearance

Fifteen desktop themes: Dragon (black and blood red), Dark, Light, Vesper, Obsidian, Dawn, Aurora, Ember, Matrix, Ocean, Forest, Rose, Solar, Arctic and Midnight. Dragon is the Baby Dragon session default, while saved and preview choices retain priority. Use `DesktopTheme::ALL` to enumerate choices, `id()` for stable persistence and `label()` for display. `next()` cycles the list. Added palettes use shared semantic colors with softly tinted desktop surfaces. Hosts own persistence and redraw.

## Interaction reference

The gallery's **Interaction** page shows shared commands/shortcuts, explicit
settings drafts, expandable tree state, bounded stream history and a million
virtual rows. Modal dialogs remove background input handlers while active and
restore focus when closed. Run `cargo run --locked --example interaction_check`
on the private headless platform. No Ratatui dependency is enabled by bd-gui.

## Live suite appearance

Call `start_theme_sync(cx, fallback, preview)` once from the application's
startup; use `choose_shared_theme` for a deliberate palette choice and
`choose_shared_font_scale` for a reviewed UI typography change (80–150%).
Read `active_theme()` and `active_font_scale()` when painting. Shared controls,
labels, window/pane chrome, text fields and multiline document painting use
scaled typography and line geometry. `TypeScale::{xs,sm,base,md,lg,xl}()`
return the live sizes; the original uppercase constants remain unscaled for
source compatibility. Apps with explicit pixel labels can opt in with
`scale_font(px(...))`; arbitrary app-owned dimensions, fixed-pixel labels,
terminal font sizes and display scaling are not implicitly transformed. A dedicated worker reads at bounded intervals
and serializes explicit writes, then GPUI invalidates all open windows and
requests a native frame. Missing/invalid settings never cause a write or reset.
The optional initial preview is process-local until a new shared setting changes.
`scripts/check` includes two independent private headless processes that
repaint after both palette and font-scale changes, plus native input and hit
geometry checks at 100% and 150%; the
Baby Dragon integration's `theme-sync-smoke` runs real automatic nested Wayland
repaints without the user's config.
