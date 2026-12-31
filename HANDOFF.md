# bd-gui · 0.5.0-dev

## 2026-12-29 · Standalone code editor foundation

Optional code presentation adds scaled line numbers, bounded theme-role lexical
spans, marker gutter and monospaced source, without changing ordinary document
view defaults. Explicit Code/Vim/Helix bindings, committed snapshot selection
and replacement, stale-revision refusal and native modal input guard share
the existing engine. Full strict checks, actual headless modal/gutter tests
at 100% and 150%, and private AT-SPI smoke all passed.

## 2026-12-29 · Shared accessibility and composition

Keyboard focus/activation, disabled and toggled semantics, grapheme-aware
native preedit/cancellation and bounded accessible single-line/multiline text
are verified. Fifteen model tests and the full shared foundation check pass.
`./scripts/accessibility-smoke` uses a fresh private nested compositor and
AT-SPI bus; an independent assistive client read real Unicode and multiline
text, set both carets, observed disabled semantics and invoked an accessible
action. AccessKit is the same already-locked transitive version, now direct.
Orca speech, physical Fcitx/IBus candidate interaction, mixed-direction text
geometry and every application's complete semantics remain unverified.

## 2026-12-26 · Foundation checkpoint

The [named foundation contracts](docs/foundation.md) now cover validated ordinary app windows, Linux Wayland layers and parent-anchored popups, explicit action binding and keyboard traversal, a bounded grapheme-aware native single-line field, stable palette IDs and contrast checks. The only new direct dependency is Unicode segmentation already locked transitively. No compositor or session install.

Full `./scripts/check` passes (10 unit tests; private headless GPUI paint, UTF-16 preedit/commit, two independent text fields, actual synthetic typing and keyboard activation, disabled traversal, desktop example help). Synweft and bd-mp3diags adopt named app windows; MP3 Diags uses the shared path/search field and explicit Apply action. Both consumer check suites passed (20 tests each; one Synweft compositor test ignored). The desktop preview is synthetic; physical Wayland/X11, scaling, screen reader, native IME and popup negotiation remain unverified.

## Previous checkpoint

Synweft uses [client_window](src/lib.rs) to request GPUI 0.3.0 client decorations on Linux. Only draw native controls and edge grips when the window actually reports client decorations. Other platforms keep the default setup. The host owns panel visibility and actions. Shared helpers fit widths and supply labelled icon buttons with hover hints.

`./scripts/check` passed. Synweft painted on a non-interactive Wayland background surface with software Vulkan. Private X11 exercised the consumer and panel resizing. Verify ordinary window decorations, move, edge resize, window controls and assistive announcements on the target desktop. Follow [the next experiment](ROADMAP.md).

## Ordinary task surfaces
The default shared action button no longer forces every variant into a
bordered raised box. Ghost is unframed; primary/secondary have restrained
outlines, danger and keyboard focus remain distinct. Inputs, documents,
cards and separators use gentler radii/contrast, preserving bounding
geometry and labels. Strict shared controls, IME and theme checks passed;
the editor, Files and Control Center mapped in isolated ordinary windows.

Unified 42px header contract: apps place useful actions/tabs in the titlebar
rather than adding a toolbar. `header_window_buttons` preserves native client
window controls and delegates close policy to the host; `header_menu_left`
opens an app command menu below its leading action. Shared strict checks
passed. Edit and Files adopt it with actual private nested renders.

## 2026-12-30 · Common motion foundation

`bd_gui::motion` owns short control, entry, exit and island-morph duration tokens and a pure monotonic retargetable MotionValue. Retargeting starts at the visible position and carries bounded velocity; settled values are exact, unchanged targets do not restart and invalid values cannot poison layout. Consumers request frames only while moving and snap for reduced motion. The Split shell consumes the same primitive for information and playback minis. No dependencies added. Full strict check passed 17 unit tests and all private headless foundation, accessibility/interaction, theme and document renders.

## 2026-12-30 · Common contextual media controls

`media_controls` provides semantic solid islands and labelled rounded
transport buttons, including a clear accent primary action. ContextChrome
uses the shared interruptible MotionValue to pin, fade and reveal transient
controls and respects reduced motion. Added two embedded Apache-licensed
Material Symbols for ten-second seek. Both video and player adopt the same
vocabulary; no media engine, backend dependency or app-specific storage logic
is introduced in the shared GUI. Strict checks passed 18 unit tests and
all private headless foundations.

## 2026-12-31 · Product palette fallback

The Dragon desktop palette provides black surfaces, deep blood-red focus
and readable red ink with separate success, warning and error roles. In a
Baby Dragon session, all theme-sync clients use the shared product fallback
when no choice exists. Explicit saved choices and process-local previews
retain priority; standalone clients may retain their own fallback. Existing
theme IDs and values are unchanged. Strict contrast tests, default/no-write
and explicit-choice tests, and the private headless theme checks pass.

## 2026-12-31 · Leading actions, trailing window controls

App actions now lead every header and minimize, maximize and close trail alone
in Windows order. `header_identity` shows a path with its end kept visible and
doubles as the drag area; `header_menu_left` replaces `header_menu_right`.
Added original split-right and split-down symbols. There is deliberately no
button-side setting yet. Synweft keeps its view switcher and right-panel toggle
on the right, beside the surfaces they control.

## 2026-12-31 · Shared tiles and slider

`tiles` owns the quick settings look: `tile`, `tile_title`, `note` and
`slider` (drag, keyboard, optional wheel). Quick settings and Settings both
use it; change the look there, never in a copy. Five original symbols were
added for Settings pages.
