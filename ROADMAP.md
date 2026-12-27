# After the foundation checkpoint

- Exercise ordinary native input, clipboard, focus traversal, mixed-direction text, screen reader output and fractional scaling on real desktops. Validate layer-shell and native popup behavior.
- Test the desktop surface preview with a compatible Wayland compositor before building a standalone shell. Keep compositor and session services separate.
- Add host-driven menus, focus-managed modal routing and further reusable controls as real consumers need them. Keep the existing editor in bd-editor.
- Maintain the [foundation contract](docs/foundation.md) and consumer checks; add API changes instead of breaking existing applications casually.

See [current evidence](HANDOFF.md).

- Promote reusable editor views from the existing bd-editor-backed Synweft
  implementation rather than inventing another document engine. Exercise
  multiline IME, drag selection, clipboard and actual assistive technology.
- Add typed native file drag/drop and external clipboard adapters only with real
  app consumers. Build virtual table columns, tree keyboard navigation and
  accessible menus against the shared registry.
