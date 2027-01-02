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

The gallery is also exposed by [bd-showcase](https://github.com/vesper-dynamics/bd-showcase)'s `./scripts/gui`. Try the visual language reference (`appearance_gallery`), primitives reference (`primitives_gallery`), motion reference (`motion_gallery`), seven-family components catalogue (`components_gallery`), and multi-composition surfaces showcase (`surfaces_showcase`) with `cargo run --locked --example <name>` (each also supports `-- --headless`). Try the animated work surface with `cargo run --release --locked --example surface_gallery`. Edit the title, scroll the content, and open or close the inspector using its edge toggle. Try the expandable activity island with `cargo run --release --locked --example island_gallery`. All examples are synthetic. See the [Baby Dragon integration map](https://github.com/vesper-dynamics/baby-dragon) for checkout layout.

## Foundation checkpoint

New applications should start from [the foundation contract](docs/foundation.md): typed window and Wayland desktop surface requests, native popups, deliberate action binding and keyboard traversal, bounded single-line native text entry, and stable semantic theme IDs. The GUI stays independent of domain state, compositor and system services.

## Modules & Component Catalog

`bd-gui` is organized into six areas, while re-exporting existing top-level module paths and flat root items for consumer compatibility.

| Area | Modules & Key Exports | Purpose |
| --- | --- | --- |
| `runtime` | `app` (`RuntimeApp`, `ShutdownPolicy`, `open_window`, `open_window_with_guard`, `install_close_guard`, `spawn_and_activate`, `is_fullscreen`, `toggle_fullscreen`), `surface` (`AppWindowSpec`, `DesktopSurface`, `DesktopRole`, `LayerMargins`, `LayerKeyboard`, `popup_options`), `display` (`DisplayInfo`, `displays`, `primary_display`, `window_display`, `window_scale_factor`, `observe_display_changes`), `lifecycle` (`is_surface_open`, `dismiss_surface`, `close_surface`, `toggle_surface`, `focus_surface`, `set_pass_through`, `set_input_bounds`, `after_painted`) | Application and window lifecycle, shutdown policies, close guards, display integration, Wayland layer-shell panels/docks/popups, and native surface lifecycle |
| `primitives` | `ui` (curated GPUI composition surface & `prelude`), `layout` (`region`, `clipped`, `stack`, `cluster`, `spacer`, `center`, `SizeClass`, `clamp_extent`, `split_proportion`), `drawing` (`paint_rounded_rect`, `paint_rule`, `icon_glyph`, `graphic_image`, `canvas`), `input` (`is_escape`, `is_activate_key`, `tab_direction`, `has_primary_modifier`, `DragThreshold`, `LinearTrack`, `wheel_step`), `focus` (`FocusReturn`, `focus_ring`, `focusable_region`, `keyboard_group`), `scroll` (`scroll_area`, `ScrollAxis`, `ScrollPosition`, `scroll_fraction`, `scroll_to_y`), `actions`, `drag`, `text_model`, `bd-ui` models | Adaptable overflow-safe layout, custom drawing, keyboard/pointer/wheel direct manipulation, focus continuity and accessibility, tracked scrolling, typed local drag-and-drop, and bounded grapheme text state |
| `components` | `actions_ui` (`PresentationMode`, `switch_control`, `segmented_control`, `toolbar`), `controls`, `icons`, `inputs` (`search_bar`, `numeric_input`, `checkbox_row`, `radio_option`, `range_slider`, `color_picker`), `text_field`, `document`, `tiles` (`slider`), `navigation` (`tab_strip`, `breadcrumbs`, `action_palette`, `pagination`), `header_menu`, `collections` (`VIRTUALIZE_THRESHOLD`, `tree_row`, `data_table`, `grid_view`, `virtual_data_table`, `virtual_tree`, `virtual_grid`), `interaction` (`virtual_list`, `ModalScope`), `scrollbar` (`ScrollBarAxis`, `render_scrollbar`, `render_scroll_bar`), `feedback` (`status_indicator`, `tooltip_card`, `alert_banner`, `confirm_dialog`), `monitoring` (`line_graph`, `sparkline`, `downsample_series`, `radial_gauge`, `bar_gauge`, `bar_chart`, `level_meter`, `live_metric_card`), `media` (`scrubber`, `time_ruler`, `timeline`, `track_header`, `waveform_view`, `downsample_peaks`, `thumbnail_strip`, `virtual_thumbnail_strip`, `precision_knob`), `media_controls` | Complete data-in, intent-out component kit across actions, inputs, navigation, collections, feedback, monitoring, and production/media, adaptable to compact and detailed modes |
| `surfaces` | `header` (`AppHeader`), `chrome` (`titlebar_shell`, `window_frame`, `header_*`, `sidebar_rail`, `splitter_*`, `panel_widths`), `work_surface` (`WorkSurface`, `SurfaceSide`), `workspace` (`SplitWorkspace`, `WorkspaceContent`, `WorkspaceIntent`, `WorkspaceResize`, `SplitAxis`), `island` (`Island`, `IslandAnchor`, `IslandAlignment`, `IslandState`, `control_island`), `popover` (`AnchoredPopover`, `PopoverPlacement`), `menu` (`PopupMenu`, `MenuItem`, `select_field`), `sheet` (`SideSheet`, `SheetEdge`), `overlay` (`modal_backdrop`, `modal_card`), `immersive` (`ImmersiveSurface`), `presence` | Unified headers, continuous resizable work surfaces with optional side regions and split, activity and control islands, trigger-attached popovers, context menus and choices, slide-in edge sheets, overlays, immersive chrome, and temporary surface lifecycle |
| `motion` | `value` (`MotionValue`, `MotionKind`, `MotionPolicy`, `FeedbackMotion`, `CONTROL`, `ENTER`, `LEAVE`, `MORPH`), `composite` (`MotionPoint`, `MotionSize`, `MotionRect`, `SurfaceTransform`, `TransformSample`, `apply_transform`, `sync_surface_input`), `chrome` (`ContextChrome`), `request_frame_if_moving` | Shared interruptible animation, reduced-motion and keyboard-immediate policy, coordinated geometry/opacity/clipping/input transforms, and zero idle frames after settle |
| `appearance` | `theme` (`DesktopTheme`, `Palette`, `color`, `canvas_bg`, `contrast_ratio`), `surfaces` (`SurfaceRole`, `SurfaceTokens`, `apply_surface`), `typography` (`TypeScale`, `TextRole`, `TextStyle`, `apply_text`), `layout` (`Space`, `Density`), `shape` (`Shape`, `BorderRole`, `Elevation`, `apply_elevation`), `states` (`ControlTone`, `ControlState`, `InteractionState`, `StateStyle`, `apply_state`), `sync` (`start_theme_sync*`, `choose_shared_*`) | Semantic surface hierarchy, typography scale, spacing/density, shape/borders/elevation, interactive component states, and live inherited `bd-theme` appearance |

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

`RuntimeApp` starts live appearance inheritance automatically via
`start_theme_sync(cx)` (resolving `Dragon` when no shared preference is saved);
call `start_theme_sync_with_preview(cx, preview)` only for explicit process-local
previews. Use `choose_shared_theme` for a deliberate palette choice and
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
