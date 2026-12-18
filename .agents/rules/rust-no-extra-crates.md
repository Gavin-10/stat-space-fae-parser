---
paths:
  - "src-tauri/**"
description: Enforces 0 extra Rust crates (OVR-02), parser output equivalence (PAR-06), and genuine std::time::Instant benchmarks (BMK-01).
---

When working in `src-tauri/`:
- Never add external crates to `src-tauri/Cargo.toml` beyond the existing `tauri`, `tauri-plugin-opener`, `serde`, and `serde_json` (`OVR-02`). Use only `std` for parsing, file I/O, benchmarking, and statistical calculations.
- Any change to `parse_unoptimized` or `parse_optimized` must preserve 100% AST and JSON output equivalence (`PAR-06`) and pass `cargo test --manifest-path src-tauri/Cargo.toml`.
- Never hardcode, pad, or falsify benchmark durations or statistical calculations; measure all runs using `std::time::Instant` (`BMK-01`).
