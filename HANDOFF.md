# bd-gui · 0.5.0-dev

## 2026-12-26 · Foundation checkpoint

The [named foundation contracts](docs/foundation.md) now cover validated ordinary app windows, Linux Wayland layers and parent-anchored popups, explicit action binding and keyboard traversal, a bounded grapheme-aware native single-line field, stable palette IDs and contrast checks. The only new direct dependency is Unicode segmentation already locked transitively. No compositor or session install.

Full `./scripts/check` passes (10 unit tests; private headless GPUI paint, UTF-16 preedit/commit, two independent text fields, actual synthetic typing and keyboard activation, disabled traversal, desktop example help). Synweft and bd-mp3diags adopt named app windows; MP3 Diags uses the shared path/search field and explicit Apply action. Both consumer check suites passed (20 tests each; one Synweft compositor test ignored). The desktop preview is synthetic; physical Wayland/X11, scaling, screen reader, native IME and popup negotiation remain unverified.

## Previous checkpoint

Synweft uses [client_window](src/lib.rs) to request GPUI 0.3.0 client decorations on Linux. Only draw native controls and edge grips when the window actually reports client decorations. Other platforms keep the default setup. The host owns panel visibility and actions. Shared helpers fit widths and supply labelled icon buttons with hover hints.

`./scripts/check` passed. Synweft painted on a non-interactive Wayland background surface with software Vulkan. Private X11 exercised the consumer and panel resizing. Verify ordinary window decorations, move, edge resize, window controls and assistive announcements on the target desktop. Follow [the next experiment](ROADMAP.md).
