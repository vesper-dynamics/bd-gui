# Working on bd-gui

Share visual roles, action surfaces and native GPUI window defaults.

Read [the checkpoint](HANDOFF.md) and check `git status -sb` and recent commits. Preserve unrelated work. Start at [the owner](src/lib.rs) and [the focused check](../synweft/scripts/window-test.py). Run `cargo check --locked`.

Keep application state and domain types outside GPUI. Pair color with labels and visible keyboard routes.

Use a module ownership header, document public contracts and follow Rustfmt. Test synthetic inputs and the affected consumer. Run `./scripts/check`, review staged changes and use `Agent:` and `Requested-by:` trailers. Keep commits local unless publication is authorized.
