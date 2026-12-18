---
name: add-tauri-command
description: Add a new Tauri IPC command in Rust, register it in src-tauri/src/lib.rs, and connect it to the Svelte 5 frontend.
---

# Add Tauri Command

Serves `.agents/specs/004-file-io-and-commands.md` (`FIO-01` through `FIO-05`) and `.agents/specs/005-user-interface.md` (`UI-01` through `UI-06`).

## Steps

1. **Define request/response types in Rust (`src-tauri/src/`)**:
   - Derive `serde::Serialize` and `serde::Deserialize` as needed.
   - Enforce the 10 MB file size ceiling (`10 * 1024 * 1024` bytes) before reading any file into memory (`OVR-03`, `FIO-05`).
   - Return `Result<T, String>` (or a structured serializable error) with human-readable error messages.
2. **Annotate and register the command**:
   - Add `#[tauri::command]` to the function.
   - Register the function inside `tauri::generate_handler![...]` in `src-tauri/src/lib.rs`.
3. **Wire the TypeScript / Svelte 5 frontend (`src/`)**:
   - Define matching TypeScript interfaces for the payload and return value.
   - Call `await invoke<ReturnType>('command_name', { ...args })` from `@tauri-apps/api/core`.
   - Store reactive state with Svelte 5 runes (`$state`, `$derived`).
4. **Verify**:
   - Run `sh .agents/scripts/check-all.sh` to validate Rust compilation, unit tests, and `npm run check`.
