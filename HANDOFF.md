# bd-gui · handoff

Updated 2027-01-01.

## True now

- The one home for shared looks: controls, tiles and slider, icons, motion,
  text fields, document view, media controls, menus and window chrome.
- Headers put app actions first and window buttons last; the shared inline menu region swaps context and groups without moving neighbouring controls.
- `theme_sync` repaints every open app when the palette or font scale changes.
- `motion` values can be redirected mid-flight and respect reduced motion.
- `presence` opens and closes temporary windows, and turns around halfway. Close
  them with `presence::dismiss`, never `remove_window`. The shell uses it.
- DocumentField exposes source viewport position and logical-line scrolling for linked preview.
- Text supports input methods and accessibility, checked with a real AT-SPI client.

## Broken or untested

- Each app still assembles its own title bar and drag area.
- Screen reader speech, real input method windows and mixed-direction text are untested.
- No setting for the window button side.

## Next

- One shared title bar with dragging, then move every app to it.
- A second consumer check for each shared control as apps adopt it.
