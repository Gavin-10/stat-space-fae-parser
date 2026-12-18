# 004. File I/O and Commands

Status: draft
Depends on: 001-overview, 002-ast-and-parser-engine, 003-benchmarking-and-statistics

## Context

Users need to parse either manually typed/pasted text, a single local text file, or an entire directory of text files, and save the resulting JSON output (as well as manual text files) to disk. Tauri IPC commands bridge the Rust file system and parser engine with the SvelteKit UI.

## Goals

- Provide Tauri commands to read/write text files, enumerate text files in a selected directory, invoke either or both parsers, and save serialized JSON outputs to disk.
- Keep file picking and saving simple and cross-platform using standard Rust `std::fs` / `std::path` and Tauri IPC.

## Non-goals

- Remote file fetching (HTTP/S3/FTP).
- Watching directories for live background auto-rebuilds.

## Requirements

- `FIO-01`: Expose a Tauri command to parse raw text provided directly from the UI editor using the selected parser mode (`unoptimized`, `optimized`, or `both` with benchmark iterations) and return the formatted JSON string plus timing results.
- `FIO-02`: Expose a Tauri command to save raw text from the UI editor to a user-specified file path so users can author and save test input files up to 10 MB.
- `FIO-03`: Expose a Tauri command to load and parse a single local text file (up to 10 MB) or all target text files within a specified local directory path.
- `FIO-04`: Expose a Tauri command to save the generated JSON output to a specified output file path (for single input/file) or output directory (writing corresponding `.json` files for a parsed directory).
- `FIO-05`: Return clear, structured error responses over Tauri IPC if a file path does not exist, permissions are denied, a file exceeds 10 MB, or parsing fails.

## Done when

- The frontend can invoke Tauri commands to author/save a text file, parse manual text, parse a single file, parse a directory of files, and write the resulting `.json` output(s) to disk.

## Open questions

- Whether native OS file-picker dialogs are desired or path input / browser file drop + path handling is preferred (without adding external Rust crates, file inputs or standard Tauri capabilities can be used).
