# Working on bd-gui

Share visual roles, controls, motion and native GPUI window defaults.

Follow the [shared rules](../baby-dragon/AGENTS.md). [HANDOFF.md](HANDOFF.md) says what is true now.

**Start in** [src/lib.rs](src/lib.rs) and [the foundation contracts](docs/foundation.md).

**Rules here**

- This is the one home for shared looks. If an app needs a control twice, it moves here.
- Keep application state and domain types outside GPUI.
- Pair color with labels and visible keyboard routes.
