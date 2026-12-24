# bd-gui

The native graphical framework for Baby Dragon applications. It builds on GPUI and provides shared window setup, presentation primitives, and a semantic desktop palette.

**Status:** `0.5.0-dev` · Linux (Wayland & X11) · `#![forbid(unsafe_code)]` · `#![deny(missing_docs)]`

## What it provides

- **Native Linux bootstrap:** `application()`, `window_options()`, `client_window()`, and client-side `resize_grips()`.
- **Semantic desktop palette (`color`, `canvas_bg`):** Warm plum-charcoal visual system mapped from `bd-theme::Role` tokens (`Panel`, `Raised`, `Hover`, `Border`, `Focus`, `Accent`, `Body`, `Muted`, and status roles).
- **Composable controls & layout:** `pill`, `segmented_track`, `button`, `tool` (with accessible tooltips), `card`, `badge`, `section_label`, `row`, and responsive `panel_widths()` clamping.

## Build a native application

1. Keep `bd-theme` beside this checkout. Use the pinned Rust toolchain on Linux with Wayland or X11.
2. Start `bd_gui::application().run(...)` on the main thread. Open a window with `window_options` for the platform defaults or `client_window` to request host-drawn decorations on Linux.
3. Build the view with GPUI. Use `segmented_track` and `pill` for focus switches, `card` and `badge` for supporting details, and `button` or `tool` for labeled actions. Attach actions and keyboard routes in your app.
4. Use `panel_widths` to fit optional side panes around a minimum center width. Check the window's negotiated decorations before drawing custom chrome. Add `resize_grips` after the main content in a client-decorated window.

Synweft shows the framework in use. [Window setup and view composition](https://github.com/vesper-dynamics/synweft/blob/main/src/workspace.rs) show where the application opens its window and owns focus. [Chrome and panel layout](https://github.com/vesper-dynamics/synweft/blob/main/src/chrome.rs) show how it composes the shared controls.

## Framework boundaries

`bd-gui` maps roles from [`bd-theme`](https://github.com/vesper-dynamics/bd-theme) to GUI colors and provides native window defaults and reusable controls. The app owns its state, routing, focus, transitions, and shutdown. Keep domain behavior in crates such as `bd-editor`, `bd-git`, and `bd-collaboration` so it can also serve a terminal app using the [`bd-ui` framework](https://github.com/vesper-dynamics/bd-ui/blob/main/docs/framework.md).

[GPUI](https://github.com/zed-industries/gpui) and `gpui_platform` are pinned at `0.3.0`.

## Verify

Run `./scripts/check` from this checkout. To verify changes to window behavior, exercise the [Synweft window checks](https://github.com/vesper-dynamics/synweft#verify). For decorations and resizing, use a normal window on the target desktop and record the backend.
