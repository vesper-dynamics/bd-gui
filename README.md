# bd-gui

Shared GPUI presentation primitives and semantic desktop palette for native Baby Dragon applications.

**Status:** `0.5.0-dev` · Linux (Wayland & X11) · `#![forbid(unsafe_code)]` · `#![deny(missing_docs)]`

## What it provides

- **Native Linux bootstrap:** `application()`, `window_options()`, `client_window()`, and client-side `resize_grips()`.
- **Semantic desktop palette (`color`, `canvas_bg`):** Warm plum-charcoal visual system mapped from `bd-theme::Role` tokens (`Panel`, `Raised`, `Hover`, `Border`, `Focus`, `Accent`, `Body`, `Muted`, and status roles).
- **Composable controls & layout:** `pill`, `segmented_track`, `button`, `tool` (with accessible tooltips), `card`, `badge`, `section_label`, `row`, and responsive `panel_widths()` clamping.

## Build & verify

Place `bd-theme` beside this checkout and run `./scripts/check` with Rust 1.100.1. The primary consumer is [Synweft](../synweft/README.md).

## Boundary

Call `application()` on the main thread and await GPUI's window creation task. The host owns routing, focus, control actions, and shutdown. [GPUI](https://github.com/zed-industries/gpui) is pre-1.0 (Apache-2.0) and pinned alongside `gpui_platform` at `0.3.0`.
