# bd-gui · handoff

## True now

- Sole graphical interface gateway across the Baby Dragon suite: owns `gpui` and `gpui_platform` and exposes `app` lifecycle helpers, curated `ui` composition primitives, shared controls, tiles and slider, icons, motion, text fields, document view, media controls, menus, `window_frame`, `sidebar_rail`, `tab_button`, `header_menu_backdrop`, and window chrome.
- Automatic theme inheritance via `start_theme_sync(cx)` resolves `bd_theme::Theme::PRODUCT_DEFAULT` (`Dragon`) when no user preference is saved and live-repaints every open app when palette or font scale changes; explicit preview stays scoped to `start_theme_sync_with_preview`.
- `WorkSurface` animates a leading or trailing contextual region in the same live window while preserving primary work. The surface gallery demonstrates editing, scrolling, and reversible inspector expansion; private graphical smoke checks focus and scroll continuity.
- `Island` animates compact, expanded and dismissed contextual activity presentations at a centered edge. The island reference retains an editable draft through collapse and dismissal; the private smoke exercises the actual controls.
- Headers put app actions first and window buttons last; the shared inline menu region swaps context and groups without moving neighbouring controls.
- `motion` values can be redirected mid-flight and respect reduced motion.
- `presence` opens and closes temporary windows, and turns around halfway. Close them with `presence::dismiss`, never `remove_window`. The shell uses it.
- DocumentField exposes source viewport position and logical-line scrolling for linked preview.
- Text supports input methods and accessibility, checked with a real AT-SPI client.

## Broken or untested

- Screen reader speech, real input method windows and mixed-direction text are untested.
- No setting for the window button side.
- Work-surface motion beyond a single side region remains open for design.

## Next

- Continue consolidating remaining per-app slider and popover wrappers into shared `bd-gui` helpers as apps are refined.
