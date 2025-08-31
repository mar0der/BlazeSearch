# BlazeSearch

Minimal, fast Windows search UI that queries plocate via WSL and opens files with the default app. Type to search; press Enter to open.

## Prereqs (Windows)
- Install Rust: https://rustup.rs (MSVC toolchain)
- Install Visual Studio Build Tools (C++ tools) for the MSVC linker
- Ensure WSL is installed and `plocate` is available inside WSL (`wsl.exe plocate --help`)

## Run
- `cargo run --release`

## Usage
- Type a query (3+ chars recommended for speed)
- Toggle “Name only” for basename-only matches (`plocate -b`)
- Press Enter to open selected file; Ctrl+Enter opens folder in Explorer

## Notes
- Paths are mapped from `/mnt/<drive>/...` to `Drive:\...`
- Result limit defaults to 500 (adjust in UI)
