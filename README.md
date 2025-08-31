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
 
---

## Requirements
- Windows 10/11 with WSL enabled
- Rust (MSVC toolchain): https://rustup.rs
- Visual Studio 2022 Build Tools (C++ components)
- plocate inside WSL: `sudo apt-get install plocate` then `wsl.exe plocate --help`

## Install & Run
1) Open this folder in VS Code or a terminal
2) Build and run: `cargo run --release`
3) Optional: create a shortcut to `target\\release\\blaze_search.exe`

## How It Works
- Uses `wsl.exe plocate` to query the index and parses NUL-delimited output
- Maps `/mnt/<drive>/...` to `Drive:\\...` for Windows
- Best performance with ≥3-character substrings

## License
MIT. See LICENSE.
