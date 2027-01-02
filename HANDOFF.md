# bd-gui · handoff

## True now

- The suite's only graphical gateway: `runtime`, `primitives`, `components`, `surfaces`, `motion` and `appearance`. Every item is exported from its area and the crate root; there are no aliases. 0.6.0 consolidated the public names ([CHANGELOG.md](CHANGELOG.md)) and every app uses them. [README.md](README.md) lists what each area contains; [docs/foundation.md](docs/foundation.md) holds the contracts.
- Every open app follows the saved palette and font scale through `start_theme_sync`; Dragon is the default.
- Headers put app actions first, then context, then a few contextual actions before the window buttons. Context shrinks or scrolls; the rest keeps its place. `attached_header_menu` opens its dropdown beneath the active group.
- `AnchoredPopover`, `PopupMenu` (context menus) and `select_field` attach to their trigger or the pointer, stay inside the window, and let an outside click reach its target.
- `ModalScope::over` keeps the work visible and inert behind a dialog.
- `SplitWorkspace` has an optional sidebar, inspector and split. Its edges resize by drag or arrow keys.
- `WorkSurface`, `Island`, `SideSheet` and `ImmersiveSurface` animate around live work, reverse midway and respect reduced motion.
- Close temporary windows with `presence::dismiss`, never `remove_window`. The shell uses it.
- Components take data and emit intent. Large lists, tables, trees and grids render only what is visible.
- Text supports input methods and accessibility, checked with a real AT-SPI client.
- `./scripts/check` runs the headless references, including `surface_interaction_check`, which drives headers, menus, dialogs and resizing with real input events.

## Broken or untested

- Screen reader speech, real input method windows and mixed-direction text are untested, including for the new menus.
- No setting for the window button side.
- bd-edit, bd-viewer and other apps still place header dropdowns by hand. `header_menu_backdrop` consumes the outside click.
- bd-files, bd-monitor and bd-settings still replace their content with `ModalScope::dialog`.

## Next

- Move apps to `attached_header_menu`, `ModalScope::over`, `PopupMenu` and `select_field`; then retire `header_menu_left` and `header_menu_backdrop`.
- Continue moving remaining per-app slider and popover wrappers into shared helpers.
