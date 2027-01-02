# bd-gui · handoff

## True now

- Sole graphical interface gateway across the Baby Dragon suite, organized into six areas (`runtime`, `primitives`, `components`, `surfaces`, `motion`, `appearance`) with compatibility aliases and flat root exports preserving existing consumer APIs.
- `runtime` provides shared application startup (`RuntimeApp`, `ShutdownPolicy`), validated window creation (`AppWindowSpec` builders, `open_window`, `open_window_with_guard`, `install_close_guard`, `spawn_and_activate`, fullscreen helpers), desktop layer-shell surface builders (`DesktopRole::{Panel, Dock, Notification, EdgeOverlay, Detached, Launcher}`, `LayerMargins`, `LayerKeyboard`), display queries (`DisplayInfo`, `window_display`, `window_scale_factor`, `observe_display_changes`), and native surface lifecycle/handoff helpers (`dismiss_surface`, `toggle_surface`, `set_pass_through`, `set_input_bounds`, `after_painted`).
- `primitives` provides the shared composition foundation over curated GPUI exports (`ui` & `prelude`): adaptable overflow-safe `layout` (`region`, `clipped`, `SizeClass`, `split_proportion`), `drawing` (`paint_rounded_rect`, `paint_rule`, `icon_glyph`, `graphic_image`), `input` (key intent helpers, `DragThreshold`, `LinearTrack`, `wheel_step`), `focus` (`FocusReturn` continuity, `focus_ring`, `focusable_region`, `keyboard_group`), `scroll` (`scroll_area`, `ScrollPosition`), typed local `drag`, and `text_model`. `examples/primitives_gallery.rs` verifies layout, canvas drawing, `FocusReturn` on Escape, and `ScrollPosition` retention headless in `./scripts/check`.
- `appearance` provides the shared visual foundation across all 15 palettes (`Dragon` default): `SurfaceRole` hierarchy (`Canvas`, `Content`, `Raised`, `Selected`, `Overlay`), scaled `TextRole` typography, `Space`/`Density` proportions, `Shape`/`BorderRole`/`Elevation` depth, and `ControlTone`/`InteractionState` states (resting, hover, pressed, selected, coexisting focus, disabled) with WCAG AA contrast checks. `examples/appearance_gallery.rs` verifies dark (`Dragon`, `Dark`) and light (`Light`, `Dawn`) rendering headless in `./scripts/check`.
- Automatic theme inheritance via `start_theme_sync(cx)` resolves `bd_theme::Theme::PRODUCT_DEFAULT` (`Dragon`) when no user preference is saved and live-repaints every open app when palette or font scale changes; explicit preview stays scoped to `start_theme_sync_with_preview`.
- `WorkSurface` animates a leading or trailing contextual region in the same live window while preserving primary work. The surface gallery demonstrates editing, scrolling, and reversible inspector expansion; private graphical smoke checks focus and scroll continuity.
- `Island` animates compact, expanded and dismissed contextual activity presentations at a centered, leading or trailing edge. Compact controls retain their position; the corners follow the expanding geometry. The island reference retains an editable draft through collapse and dismissal and demonstrates independent work actions beside the anchored presentation.
- Headers put app actions first and window buttons last; the shared inline menu region swaps context and groups without moving neighbouring controls.
- `components` provides seven data-in, intent-out families adaptable to `PresentationMode::{Compact, Detailed}`: actions (`switch_control`, `segmented_control`, `toolbar`, buttons/icons), inputs (`search_bar`, `numeric_input`, `checkbox_row`, `radio_option`, `range_slider`, `color_picker`, `TextField`, `Slider`, `DocumentField`), navigation (`tab_strip`, `breadcrumbs`, `action_palette`, `pagination`, `header_menu`), collections (`tree_row`, `data_table`, `grid_view`, `virtual_list`, `scrollbar`), feedback (`status_indicator`, `tooltip_card`, `alert_banner`, `confirm_dialog`, `ModalScope`, progress/badges), monitoring (`line_graph`, `sparkline`, `radial_gauge`, `bar_gauge`, `bar_chart`, `level_meter`, `live_metric_card`), and production/media (`scrubber`, `time_ruler`, `timeline`, `track_header`, `waveform_view`, `thumbnail_strip`, `precision_knob`, `media_controls`). `examples/components_gallery.rs` paints all seven families in Detailed and Compact modes headless in `./scripts/check`.
- `motion` builds on `MotionValue` with `MotionKind`, `MotionPolicy` (reduced motion and keyboard-immediate), `FeedbackMotion`, `MotionPoint`, `MotionSize`, `MotionRect`, `SurfaceTransform` (coordinated geometry, opacity, clipping, and input gating), `ContextChrome`, and `request_frame_if_moving`. `examples/motion_gallery.rs` verifies mid-flight reversal, settle-to-idle, dismiss gating, and immediate policy headless in `./scripts/check`.
- `presence` opens and closes temporary windows, and turns around halfway. Close them with `presence::dismiss`, never `remove_window`. The shell uses it.
- DocumentField exposes source viewport position and logical-line scrolling for linked preview.
- Text supports input methods and accessibility, checked with a real AT-SPI client.

## Broken or untested

- Screen reader speech, real input method windows and mixed-direction text are untested.
- No setting for the window button side.
- Work-surface motion beyond a single side region remains open for design.

## Next

- Continue consolidating remaining per-app slider and popover wrappers into shared `bd-gui` helpers as apps are refined.
