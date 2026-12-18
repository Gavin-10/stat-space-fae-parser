# 001. Overview

Status: draft
Kind: software
Depends on: none

## Context

`stat-final` is a local desktop application built with Tauri 2 (Rust backend) and SvelteKit + TypeScript + Tailwind CSS (frontend). It parses custom domain-specific text files into an Abstract Syntax Tree (AST) and serializes the result to JSON. Created for a statistics course final project—serving students, learners, and academic instructors/graders—its primary evaluation criteria are functional correctness and rigorous statistical timing comparisons between an unoptimized baseline parser and an optimized parser.

## Goals

- Parse custom domain-specific text from manual editor input, a selected file, or a selected directory of files into JSON and save the resulting JSON to disk.
- Implement two distinct versions of the parser in Rust: an unoptimized baseline version (naive string allocations and standard data structures) and an optimized version (zero-copy slices, streaming/buffered I/O, and algorithmic/data-structure optimizations).
- Measure and compare execution times across single and repeated benchmark runs, presenting built-in statistical metrics and visual charts side by side in the user interface.

## Non-goals

- User authentication, authorization, network/cloud sync, or multi-tenant storage.
- Pulling in external third-party Rust crates beyond the existing Tauri/Serde scaffold (`tauri`, `tauri-plugin-opener`, `serde`, `serde_json`).
- Processing single files larger than 10 MB.

## Requirements

- `OVR-01`: The application must run locally as a Tauri 2 desktop application using the existing Svelte 5 + SvelteKit + TypeScript + Tailwind CSS v4 frontend and Rust (2024 edition) backend.
- `OVR-02`: All custom parsing, benchmarking, and statistical computations in the Rust backend must use only the Rust standard library (`std`) and the already-configured `serde` / `serde_json` / `tauri` dependencies, introducing 0 additional external Rust crates.
- `OVR-03`: Both the unoptimized and optimized parsers must process typical text files up to 10 MB without crashing or blocking the UI thread permanently.
- `OVR-04`: The unoptimized and optimized parsers must produce identical AST and JSON outputs for any valid input text.
- `OVR-05`: The application requires no authentication, network access, or regulated personal data handling (local-only operation).

## Done when

- All specifications (`001` through `005`) are implemented and verified.
- Users can input or select text files/directories, parse them into JSON, save the output, and inspect side-by-side statistical timing comparisons and histograms between the unoptimized and optimized parsers.

## Open questions

- Resolved: The SpaceFae custom text grammar and AST (`SpaceFaeFile`) are defined in `.agents/specs/002-ast-and-parser-engine.md` and `src-tauri/src/AST.rs`.
