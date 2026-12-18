---
name: add-grammar-rule
description: Implement or update a custom text grammar rule and AST node across both parse_unoptimized and parse_optimized with output equivalence tests.
---

# Add Grammar Rule

Serves `.agents/specs/001-overview.md` (`OVR-02`, `OVR-04`) and `.agents/specs/002-ast-and-parser-engine.md` (`PAR-01` through `PAR-06`).

## Steps

1. **Define or update the AST node** in `src-tauri/src/`:
   - Derive `serde::Serialize`, `Debug`, `Clone`, and `PartialEq`.
   - Ensure deterministic JSON field ordering (`serde_json`).
2. **Implement in `parse_unoptimized` (`PAR-02`)**:
   - Write the straightforward baseline implementation using owned `String` allocations, `.to_string()`, and standard collection passes.
   - Return structured syntax errors with line and column numbers on malformed input (`PAR-04`).
3. **Implement in `parse_optimized` (`PAR-03`)**:
   - Write the optimized counterpart using zero-copy string/byte slices (`&str` / `&[u8]`), single-pass scanning, and pre-allocated vector capacities (`Vec::with_capacity`).
   - Return matching structured syntax errors with line and column context (`PAR-04`).
4. **Write equivalence and edge-case tests (`PAR-06`)**:
   - Add Rust unit tests in `src-tauri/src/` asserting `parse_unoptimized(input) == parse_optimized(input)` and `serde_json::to_string(&ast_unopt) == serde_json::to_string(&ast_opt)`.
   - Include malformed input test cases to verify line/column error reporting.
5. **Verify**:
   - Run `sh .agents/scripts/check-all.sh` (or `cargo test --manifest-path src-tauri/Cargo.toml`) and confirm all tests pass with 0 external crates added.
