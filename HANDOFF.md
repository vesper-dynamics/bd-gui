# bd-gui · 0.5.0-dev

Synweft uses [client_window](src/lib.rs) to request GPUI 0.3.0 client decorations on Linux. Only draw native controls and edge grips when the window actually reports client decorations. Other platforms keep the default setup. The host owns panel visibility and actions. Shared helpers fit widths and supply labelled icon buttons with hover hints.

`./scripts/check` passed. Synweft painted on a non-interactive Wayland background surface with software Vulkan. Private X11 exercised the consumer and panel resizing. Verify ordinary window decorations, move, edge resize, window controls and assistive announcements on the target desktop. Follow [the next experiment](ROADMAP.md).
