# Reusable GUI foundation

This is the development API checkpoint for Baby Dragon applications and a future desktop shell. Prefer additive changes to the named contracts below; a breaking change needs a documented migration and tests at all consumers. GPUI is pinned to 0.3.0; this is not a 1.0 or binary ABI guarantee.

| Contract | Owner | Use |
| --- | --- | --- |
| Semantic appearance, surfaces, typography, spacing, shape & states | `appearance/{theme,surfaces,typography,layout,shape,states,sync}.rs` | Stable lowercase theme IDs (`Dragon` default, 15 dark/light palettes), WCAG AA contrast-tested `SurfaceRole` hierarchy, scaled `TextRole` typography, `Space`/`Density` proportions preserving usable hit targets, `Shape`/`BorderRole`/`Elevation` depth, and `ControlTone`/`InteractionState` (resting, hover, pressed, selected, coexisting focus ring, disabled). |
| Application & window lifecycle | `runtime/app.rs`, `runtime/surface/mod.rs` | `RuntimeApp` (`ShutdownPolicy`, automatic theme sync), validated `AppWindowSpec` (title, transparency, fullscreen, display), primary/secondary window opening and weak-entity close guards. |
| Desktop layers & native surfaces | `runtime/surface/desktop.rs`, `runtime/lifecycle.rs` | Explicit background, full-span panel, centered dock, passive notification/edge overlay, detached popover and launcher requests with validated `LayerMargins` and `LayerKeyboard`, plus shared surface open/dismiss/toggle/input-region/painted-handoff helpers. |
| Display integration | `runtime/display.rs` | Connected/primary/window `DisplayInfo`, logical bounds, available insets, scale factor, and bounds/display change observation. |
| Parent-relative popup | `runtime/surface/popup.rs` | Native positioning and explicit input grab; open from triggering pointer-down for a menu grab. Handle native failure or render an in-window fallback. |
| Layout, drawing, input, focus & scroll primitives | `primitives/{ui,layout,drawing,input,focus,scroll,actions,drag}.rs` | Curated GPUI composition surface, overflow-safe `region`/`clipped`/`SizeClass`/`split_proportion`, `paint_rounded_rect`/`paint_rule`/`icon_glyph`, `DragThreshold`/`LinearTrack`/key intent helpers, `FocusReturn`/`focus_ring`/`focusable_region`/`keyboard_group`, `scroll_area`/`ScrollPosition`, and typed local `drag`. |
| Native single-line field | `primitives/text_model.rs`, `components/text_field/` | Bounded Unicode model, native UTF-16 composition, selection/caret and clipboard; host observes committed values only and explicitly submits or persists. |
| Component families | `components/{actions_ui,controls,icons,inputs,navigation,collections,feedback,monitoring,media/*,media_controls,tiles,header_menu,scrollbar,interaction,text_field,document}` | Data-in, intent-out reusable controls across actions, inputs (natural wheel, click, drag, and keyboard adjustment), navigation, collections (`VIRTUALIZE_THRESHOLD`, `virtual_data_table`, `virtual_tree`, `virtual_grid`), dual-axis bidirectional `scrollbar` (`render_scrollbar`, `render_scroll_bar`), feedback, resolution-aware monitoring (`line_graph`, `sparkline`, `downsample_series`, gauges, `bar_chart`, `level_meter`), and production/media (`scrubber`, `timeline`, `time_ruler`, `track_header`, `waveform_view`, `downsample_peaks`, `thumbnail_strip`, `virtual_thumbnail_strip`, `precision_knob`), adaptable to `PresentationMode::{Compact, Detailed}`. |
| Surfaces | `surfaces/{header,chrome,work_surface,workspace,island,popover,menu,sheet,overlay,immersive,presence}.rs` | `AppHeader`, window chrome, continuous `WorkSurface` and resizable `SplitWorkspace`, `Island` and `control_island`, trigger-attached `AnchoredPopover`, `PopupMenu` and `select_field`, `SideSheet`, `ImmersiveSurface`, overlays and temporary surface lifecycle. |
| Shared motion & transitions | `motion/{value,composite,chrome}.rs` | Interruptible Hermite `MotionValue`, `MotionKind`/`MotionPolicy` (reduced motion and keyboard-immediate), `FeedbackMotion`, `MotionPoint`/`MotionSize`/`MotionRect`, `SurfaceTransform` (coordinated bounds, opacity, clipping and input gating), `ContextChrome`, and `request_frame_if_moving`. |

## Test entry points

- `./scripts/check`: strict formatting/lint/test/doc gates and the headless GPUI foundation check.
- `cargo run --locked --example gallery`: ordinary window with shared fields and actions.
- `cargo run --locked --example desktop_surface`: ordinary synthetic desktop preview. Explicit `--layer-panel` requests a non-reserving Wayland panel; never installs a session or changes the user's desktop settings.

The headless example paints two independent text fields, exercises native UTF-16 preedit and commit, sends synthetic keystrokes, tabs through both fields and invokes a ready button once. The disabled button is skipped by Tab. It runs on GPUI's private headless platform without a display server.

## Boundaries

Keep compositor, display output, input devices, application launch policy, IPC, notification service, configuration and session management in separate host projects. A layer request is only a request; it never falls back to a floating window silently. No wallpaper setting, application launching, file operation or system configuration occurs through a widget alone.

The backdrop is an occluding visual scrim, not a focus trap; hosts must remove/gate underlying actions and restore focus. The single-line field is not a full document editor, secret input, or undo history. Multiline/over-limit input is rejected rather than truncated. Physical IME/clipboard, mixed-direction shaping/selection, pointer drag, scaling, screen readers, compositor negotiation and native popup dismissal require workstation validation. Do not claim full accessibility or compositor compatibility from the headless checks.

## Shared interaction checkpoint

The renderer-neutral `bd-ui` models are imported with default features disabled:
no Ratatui, display server or terminal I/O dependency is required. A
`command::Registry` owns typed action identities, availability and conflict-checked
shortcut bindings. Both a menu and a shortcut yield intent only; host code
rechecks availability and authority. `model::{VirtualRows, Stream, Draft}` cover
viewport bounds, retained stream rows with eviction counts, and explicit settings
transactions with conflict detection.

`interaction::ModalScope` presents one decision and restores focus on deliberate
close. `over` is the standard form: the work stays rendered and in place behind
the scrim but receives no pointer input, Tab stays in the dialog, and shortcuts
stop there. Plain typed characters still bubble because text entry relies on it,
so a host that binds bare letters checks `is_open`. `dialog` builds the dialog
alone for hosts that render it instead of their content. `interaction::virtual_list` renders only the
visible range, with `selectable_row` for keyboard and accessibility cues. Large
tables, trees, grids, and horizontal thumbnail strips share this viewport-windowed
pattern (`virtual_data_table`, `virtual_tree`, `virtual_grid`,
`virtual_thumbnail_strip`), while small collections (`<= VIRTUALIZE_THRESHOLD`)
render directly. Shared `scrollbar` supports both `UniformListScrollHandle` and
dual-axis `ScrollHandle` (`render_scrollbar`, `render_scroll_bar`) with click,
drag, and wheel synchronization and bounded geometry on short tracks. Dense
`line_graph`, `sparkline`, and `waveform_view` displays downsample to rendered
pixel resolution (`downsample_series`, `downsample_peaks`) while preserving
peaks, troughs, and `None` gaps. The native gallery's Interaction page exercises
a million virtual rows, a tree, typed commands and a settings draft. The private
`interaction_check` tests actual modal keyboard routing, activation, cancellation
and focus restoration.

The optional `document` feature provides `document::DocumentField`, a bounded
native multiline view over `bd_editor::document::session::Session`. Committed
snapshots, byte selections and chronological history are owned by bd-editor.
Only visible lines are shaped, native UTF-16 requests map to UTF-8 ranges, and
temporary composition never commits until explicitly accepted. The widget has
no file I/O. The headless document check exercises real native preedit, range
geometry, newline and undo. Physical IME, bidi, clipboard, mouse and screen
reader behavior remains to be validated, and overlapping surrounding-text
composition requests fail closed rather than editing ambiguous ranges.

Typed local drag payloads include source identity and a view revision. Dropping
yields a proposal to validate; stale/self drops are rejected by the shared
model. The gallery offers a keyboard alternative. External file drops and
physical pointer sequences require separate validation.

### Keyboard navigation and assistive technology

Shared buttons, pills, icon tools, selectors, switches and list rows have
keyboard focus stops and visible focus indication; attach the normal
`on_click` or action callback and place the controls in a `keyboard_group`.
Tab/Shift+Tab move through the rendered controls, Enter/Space invoke their
actions; disabled actions are not activatable or in the tab order. Dialogs
expose their accessible title and modal semantics. Virtualized lists still
need host navigation to reveal offscreen items.

The single-line and multiline controls expose real AccessKit text runs to the
Linux AT-SPI bridge, including Unicode text, current selection and caret
actions. Visible shaped geometry is supplied where reliable. For documents
larger than 64 KiB or 1024 lines, the accessible text is a bounded excerpt
around the caret; a description indicates this limit. This is not yet a
complete large-document screen-reader navigation engine. An unsupported
mixed-direction geometry calculation is omitted rather than misreported.
A direct AccessKit dependency uses exactly GPUI's existing version.

Native composition keeps committed text unchanged until commit, restores
selection on cancellation, rejects unrelated replacement ranges, and avoids
stealing candidate navigation or AltGr/preferred-character input. The
headless checks exercise application input-handler callbacks; these do not
substitute for a physical IBus/Fcitx/CJK candidate-window test.

Optional Linux integration smoke: `./scripts/accessibility-smoke` (requires
a built sibling compositor, KWin virtual backend, unprivileged user
namespaces, D-Bus, AT-SPI registry and Python dbus bindings). It explicitly
creates private mount, network and PID namespaces, a private /tmp and
session bus. It verifies the actual screen-reader protocol exposes Unicode
single-line/multiline text, caret changes and working accessible button
activation. It does not run Orca, install services or test the host desktop.
The shared UI foundation enables screen-reader support but does not claim
all application-specific widgets are accessible.

The optional DocumentField code presentation used by Vesper Edit reserves a
scaled one-based gutter, accepts caller-supplied line-local role spans and
current-snapshot marker roles, and uses a monospaced font. It shares the same
shaping/selection/IME and AT-SPI geometry with ordinary document views. Public
selection and replacement require the current committed revision and complete
grapheme boundaries. Optional explicit Vim/Helix modes use bd-editor's
document bindings and suppress native input commits while in normal mode.
The actual headless document check verifies scaled gutter geometry, modal
motion/delete/undo/insert and stale replacement refusal; the private AT-SPI
smoke continues to pass.

## Quiet ordinary interfaces

Prefer an uncluttered task surface with the user's content as the main event.
Use ghost actions for ordinary toolbar commands, restrained filled controls
for the current action and clear error/focus indications. Disabled actions
retain identity and geometry without heavy chrome. Shared input fields,
buttons, rows and dialogs use softer corners; separators are lower contrast
than text and focus rings. Reveal secondary commands from the originating
control rather than displaying every feature or permanently advertising
keyboard shortcuts. Keep the accessible label, keyboard route and explicit
review for destructive operations.

### Unified app header
Use the 42 logical-pixel titlebar as the application action surface where
space permits. App actions lead at the left, starting with the hamburger where
an app has one; the document or location follows; minimize, maximize and close
trail at the right, with at most a few contextual actions immediately before
them. `AppHeader` composes this: its `identity` keeps the end of a path visible
while the free space drags the window, and its middle yields before the actions
or window buttons move. A toggle for a right-hand panel
may stay on that side. Keep an actual drag spacer (and drag-capable app
identity), not a draggable container swallowing actions. Open menus below the
originating action. Put tabs in the same header if they fit; scroll
a bounded tab strip and keep usable drag space. On narrow windows, provide
a deliberate responsive fallback rather than clipping essential controls.

### Expanding header menus

`header_menu_region` combines the hamburger and a bounded header slot. The
host supplies the ordinary content, named groups and the width available to
the slot. Expansion replaces content only inside that slot; neighbouring
controls retain their geometry. The shared component emits `HeaderMenuIntent`
for toggling, group activation, hover switching and Escape. Apply the intent
to `HeaderMenuState`; its return value indicates collapse and lets the host
restore focus to its work surface. The host owns the actual group actions and
uses `header_menu_dropdown` for its anchored menu. A simple popup does not
need an inline group strip.

`attached_header_menu` takes the same arguments plus the dropdown itself. It
opens beneath the active group wherever that group is painted, and an outside
click emits `Dismiss` and still reaches its target. New headers use it; hosts on
`header_menu_region` keep placing their dropdown with `header_menu_left` and
`header_menu_backdrop`, which consumes the outside click.

## Popovers, menus and choices

`AnchoredPopover` and `PopupMenu` measure their trigger: wrap the control with
`trigger` and render the surface anywhere in the same window. They flip to the
other side of the trigger when space runs out, stay inside the window, grow with
their content and scroll only when the window cannot hold it. The trigger toggles
them; any other outside press dismisses them and still reaches its target.

`PopupMenu::open_at_pointer` serves context menus. Call it from the press that
requested the menu. `select_field` pairs a labelled value with its list of options.
Entries are data: disabled ones are shown but skipped, and the host rechecks
availability when a selection arrives.

## Choosing between similar components

| Use | Instead of |
| --- | --- |
| `tab_strip` for a set of open documents or places; it scrolls and reveals the active tab | `tab_button`, the single tab for headers that compose their own strip |
| `segmented_control` for alternate views of the same content | `pill`, the single segment for a custom track |
| `banner` for a one-line notice | `alert_banner`, when the notice needs a title, detail or an action |
| `empty_action` when one action fills the surface | `empty_state`, when there is nothing useful to offer |

## Continuous work surfaces

`WorkSurface` composes a window-wide primary work view and a leading or trailing contextual region. Applications supply persistent content and the expanded intent, not animation frames. The shared surface interpolates the region's real layout width, retains a discoverable edge toggle, clamps the expansion to the available space, and respects reduced motion. Reversing direction retargets from the displayed position. The original view and its scroll handle remain in place; pointer activation of the rail does not take keyboard focus from the work. The contextual body's own state belongs to the host.

The first reference is `cargo run --release --locked --example surface_gallery` (`./scripts/gui --surface` in bd-showcase). `./scripts/surface-smoke` exercises the real window, edited title, retained input focus, and restored scroll position in a private compositor.

`SplitWorkspace` takes `WorkspaceContent`: the primary work, and optionally a second
view, a leading sidebar and a trailing inspector. Regions that are not supplied
take no space. Open edges and the split drag, and answer arrow keys when focused.
Movement arrives as `WorkspaceResize`; pass it to `apply_resize`, which follows the
pointer without animation and protects the primary work's minimum. Sizes come from
the workspace's own container.

## Contextual islands

`Island` presents one ongoing activity at an upper or lower edge of its work surface, centered by default or aligned to a leading or trailing edge with `with_alignment`. Compact information and actions stay in their original position as the contextual body extends inward. Corner geometry follows the displayed expansion continuously, rather than changing abruptly when a capsule becomes a sheet. The host supplies persistent views and chooses compact, expanded or dismissed presentation. Shared motion retargets actual width, height and opacity from the displayed geometry, including interrupted dismissal, and respects reduced motion. Dismissing only removes the presentation; the activity and its draft remain host-owned.

`cargo run --release --locked --example island_gallery` (or `./scripts/gui --island` from bd-showcase) demonstrates a draft that expands, collapses and reappears without losing its text. Pass `--anchored` after the example to see a trailing island expand in place alongside an independent work action. `./scripts/island-smoke` exercises both presentations, retained draft and unchanged work/control geometry in a private compositor.
