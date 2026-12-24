# Contributing

Start with [the project guide](AGENTS.md). Reproduce a single behavior with synthetic inputs. Keep application state and domain types outside GPUI. Pair color with labels and visible keyboard routes.

Use the pinned Rust toolchain on Linux. Run `cargo check --locked` from this checkout, then `./scripts/check`. Update the relevant guide and [handoff](HANDOFF.md) with observed results and limits. Check affected callers from their own checkout and refresh the integration map after committing.
