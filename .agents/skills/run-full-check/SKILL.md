---
name: run-full-check
description: Run all project verification gates including Cargo dependency count check, Rust unit tests, clippy, and SvelteKit typechecks.
---

# Run Full Check

Serves `.agents/specs/001-overview.md` (`OVR-02`, `OVR-04`), `.agents/specs/002-ast-and-parser-engine.md` (`PAR-06`), `.agents/specs/003-benchmarking-and-statistics.md` (`BMK-06`), and `.agents/specs/005-user-interface.md` (`UI-06`).

## Steps

1. **Execute the verification script**:
   - Run `sh .agents/scripts/check-all.sh`.
2. **Fix any reported issues**:
   - If the `Cargo.toml` dependency audit fails, remove any extra crates beyond `tauri`, `tauri-plugin-opener`, `serde`, and `serde_json`.
   - If `cargo test` fails on parser equivalence or statistical accuracy, inspect the failing test and fix the implementation without altering test expectations.
   - If `npm run check` reports Svelte 5 or TypeScript diagnostics, resolve all type and rune errors in `src/`.
3. **Re-run `sh .agents/scripts/check-all.sh`** until it exits with code 0.
