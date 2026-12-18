# stat-final

## How to work here

- **Verify before finishing**: Run `cargo test --manifest-path src-tauri/Cargo.toml` and `npm run check` before declaring any task done.
- **Maintain parser equivalence**: Every change to `parse_unoptimized` or `parse_optimized` must produce identical ASTs and JSON strings across all test fixtures (`PAR-06`).
- **Preserve statistical integrity**: Measure all execution durations cleanly with `std::time::Instant` (`BMK-01`) and compute statistics accurately in pure Rust; never hardcode, pad, or falsify timings or statistical results.
- **Zero extra Rust crates**: Implement parsing, file I/O, benchmarking, and statistics using only the Rust `std` library and existing `serde`/`serde_json`/`tauri` dependencies (`OVR-02`).

## Project Overview

`stat-final` is a local desktop application built for a statistics course final project. It parses a custom domain-specific text format into an Abstract Syntax Tree (AST) and serializes it to JSON, comparing an unoptimized baseline parser against an optimized parser with rigorous statistical benchmarks and visual distributions.

- **Kind**: Software (Desktop application)
- **Frontend Stack**: Svelte 5 (`^5.56.3`), SvelteKit (`^2.65.1`, `@sveltejs/adapter-static`), TypeScript (`~6.0.3`), Vite (`^8.0.16`), Tailwind CSS v4 (`@tailwindcss/vite`), `@lucide/svelte`, `@tauri-apps/api` v2
- **Backend Stack**: Rust (Edition 2024), Tauri v2, `serde`, `serde_json`, `tauri-plugin-opener`

## Specifications

The specs in `.agents/specs/` (`.agents/specs/README.md` lists them) define what this project must do:
- `001-overview.md` — Project goals, local-only operation, 10 MB file size ceiling, zero external crate constraint.
- `002-ast-and-parser-engine.md` — AST definitions, `parse_unoptimized` (naive allocations), `parse_optimized` (zero-copy/single-pass), and output equivalence tests.
- `003-benchmarking-and-statistics.md` — High-resolution timing (`std::time::Instant`) and pure-Rust descriptive/comparative stats (mean, median, std dev, min/max, speedup ratio, 95% CI, Welch's t-test and p-value).
- `004-file-io-and-commands.md` — Tauri IPC commands for manual text authoring/saving, single-file and directory parsing, and saving JSON outputs.
- `005-user-interface.md` — SvelteKit UI for input, JSON preview/export, side-by-side statistical table, and timing histogram/charts.

When a spec changes, revisit the skills with `/skills update` and the agents with `/agents update`.

## Commands

- **Install frontend dependencies**: `npm install`
- **Run full Tauri desktop app in dev mode**: `npm run tauri dev`
- **Run frontend dev server only**: `npm run dev`
- **Typecheck & validate Svelte/TypeScript**: `npm run check`
- **Build frontend**: `npm run build`
- **Build Tauri desktop bundle**: `npm run tauri build`
- **Run all Rust unit tests**: `cargo test --manifest-path src-tauri/Cargo.toml`
- **Run a single Rust unit test**: `cargo test --manifest-path src-tauri/Cargo.toml <test_name>`
- **Check Rust compilation**: `cargo check --manifest-path src-tauri/Cargo.toml`
- **Lint Rust code**: `cargo clippy --manifest-path src-tauri/Cargo.toml`

## Layout

- `src/` — SvelteKit frontend source (`src/routes/+page.svelte`, components, and TypeScript types).
- `src-tauri/` — Rust Tauri v2 backend (`src-tauri/src/lib.rs`, `src-tauri/src/main.rs`, `src-tauri/Cargo.toml`, `src-tauri/tauri.conf.json`).
- `static/` — Static frontend assets.
- `.agents/specs/` — Numbered project specifications (`001`–`005`).
- `.agents/skills/` — Project skills (`<name>/SKILL.md`).
- `.agents/agents/` — Custom project agents (`<name>.md`).
- `.agents/rules/` & `.agents/guardrails/` — Project rules and safety guardrails.
- `.agents/scripts/` — Versioned support scripts.
- `.agents/workers/` — Scheduled or background agent jobs.
- Working files (downloads, drafts, test data) go in `.agents/scratch/`, which git ignores.

## Scripts

- `.agents/scripts/check-all.sh` — Audits `src-tauri/Cargo.toml` for the 0-extra-crate rule (`OVR-02`), runs `cargo test`, `cargo clippy`, and `npm run check`. Run with `sh .agents/scripts/check-all.sh`.
- `.agents/scripts/generate-sample-inputs.sh` — Generates small, medium, and large (up to 10 MB) sample text files in `.agents/scratch/samples/` for equivalence and benchmark testing. Run with `sh .agents/scripts/generate-sample-inputs.sh [optional_seed_file]`.

## Conventions & Boundaries

- **Svelte 5 Runes only**: Use `$state`, `$derived`, and `$props` exclusively in `.svelte` files. Never use legacy Svelte 4 `export let` or `writable` stores for local component state.
- **File Picking without extra crates**: Use local path inputs and browser file/folder selection together with Tauri IPC commands (`std::fs`/`std::path`) rather than adding external Rust crates.
- **No extra Rust dependencies**: Never add crates to `src-tauri/Cargo.toml` without explicit user approval (`OVR-02`).
- **Local-only & 10 MB limit**: Enforce a 10 MB maximum file size (`OVR-03`, `FIO-05`); do not add network requests, auth, or external telemetry (`OVR-05`).
- **Tauri command registration**: Register every new `#[tauri::command]` in `tauri::Builder::default().invoke_handler(tauri::generate_handler![...])` inside `src-tauri/src/lib.rs`.

## Gotchas

- **Frontend Static Adapter**: SvelteKit uses `@sveltejs/adapter-static` with `ssr = false`; all Tauri `invoke()` calls must run in the browser context.
- **Benchmarking in Debug vs. Release**: Rust debug builds (`cargo test` / `tauri dev`) include unoptimized compiler output; keep comparative benchmark runs consistent within the active build profile and avoid measuring disk I/O inside pure parser timing loops unless benchmarking end-to-end file loads.

## Open Questions

- Resolved: The SpaceFae custom text grammar and AST (`SpaceFaeFile` in `src-tauri/src/AST.rs`) are documented in `.agents/specs/002-ast-and-parser-engine.md`.

@EXPERIENCE.md
