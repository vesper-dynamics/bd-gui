# Changes

## 0.6.0 · Unreleased

One name and one import path for each shared item. Appearance and behavior are unchanged apart from the fix below. There are no compatibility aliases.

| 0.5 | 0.6 |
| --- | --- |
| Module paths such as `interaction::ModalScope`, `media_controls::media_island` | The crate root or its area: `bd_gui::ModalScope` |
| `run_standard_window(id, title, transparent, build)` | `RuntimeApp::new().run_window(spec, build)` |
| `open_standard_window` | `AppWindowSpec::standard(id)?` and `open_window` |
| `window_options`, `client_window`, `apply_transparent_background` | `AppWindowSpec` |
| `AppWindowSpec::options(cx, display)` | `options(cx)`, with `with_display` |
| `title_str()` | `title()` |
| `RuntimeApp`, `AppWindowSpec`, `DesktopSurface` setters such as `title(…)`, `headless(…)` | `with_title(…)`, `with_headless(…)` |
| `is_fullscreen`, `toggle_fullscreen`, `window_scale_factor` | The methods on `Window` |
| `matches!(window.window_decorations(), Decorations::Client { .. })` | `is_client_decorated(window)` |
| Fallible `new` on `TextField`, `DocumentField`, `TextBuffer`, `LogicalSize`, `LayerMargins`, `DesktopSurface`, `AppWindowSpec` | `try_new` |
| `button_variant(id, label, variant)` | `button(id, label, variant)` |
| `button(id, label, selected)` | `button` with `ButtonVariant::Primary` or `Ghost` |
| `ControlTone` | `ButtonVariant` |
| `render_scrollbar`, `render_scroll_bar` | `scrollbar(id, &handle, axis, state, cx)` |
| `ScrollBarAxis`, `TrackAxis`, `SplitAxis` | `Axis` |
| `cluster(gap)`, `stack(gap)` | `row().gap(gap)`, `col().gap(gap)` |
| `selectable_row`, `select_button` | `list_row`, `select_field` |
| `Slider::wheel()` | On by default; `wheel_enabled(false)` turns it off |
| `reduced: bool` on motion and surfaces | `MotionPolicy` |
| `moving(now)`, `gone(now)` | `is_moving(now)`, `is_gone(now)` |
| `choose_shared_*` returning `bool`; `theme_sync_error` returning text | `Result<(), ThemeError>`; `Option<ThemeError>` |
| `theme_sync::start_with_store` | `start_theme_sync_with_store` |
| `control_island(anchor, alignment, content)` | `control_island(alignment, content)`; the anchor never had an effect |
| `NativeScrollHandle`, `NativeFocusHandle`, `AccessibilityRole` | The types in `ui` |

- Components accept any element ID; those that number their rows or segments keep a fixed prefix.
- Helper calculations that no caller used, such as sample reduction and range stepping, are private or removed.
- Fix segmented controls that share labels: each segment now keeps its own focus and state.

## 0.5.0 · Unreleased

Share visual roles, action surfaces and native GPUI window defaults. See [current behavior](README.md).

- Add validated named app windows, layer-shell roles and parent-relative popups.
- Add explicit action binding, keyboard traversal and a reusable bounded native single-line text field.
- Test theme contrast, invalid dimensions and real private-headless GPUI input/activation; provide a synthetic desktop preview.
