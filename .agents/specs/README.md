# Project Specifications

`stat-final` is a software project (Tauri 2 + SvelteKit + TypeScript + Rust desktop application) that parses a custom domain-specific text format into JSON and statistically benchmarks an unoptimized parser against an optimized parser.

## Execution Order

- [001-overview.md](001-overview.md) — Project purpose, audience, tech stack, and global constraints (local-only, no extra external Rust crates, files under 10 MB).
- [002-ast-and-parser-engine.md](002-ast-and-parser-engine.md) — Custom text grammar & AST definition, unoptimized baseline parser, optimized parser, JSON serialization, and equivalence tests.
- [003-benchmarking-and-statistics.md](003-benchmarking-and-statistics.md) — High-resolution timing harness and pure-Rust statistical engine (mean, median, std dev, speedup, confidence interval, p-value).
- [004-file-io-and-commands.md](004-file-io-and-commands.md) — Tauri IPC commands for manual text saving/parsing, single-file and directory parsing, and saving JSON outputs.
- [005-user-interface.md](005-user-interface.md) — SvelteKit UI for text editing, file/directory parsing, JSON preview/export, side-by-side statistical comparison, and run-time histogram/chart visualization.
