# Documentation: https://github.com/casey/just
# Cheat sheet: https://cheatography.com/linux-china/cheat-sheets/justfile/

# List all available scripts
[private]
default:
    @just --list --unsorted

# Init submodules. Warning: may discard changes
[group("configuration")]
init-submodules:
    git submodule update --init --recursive

# Format all crates in the workspace
[group("maintenance")]
format *ARGS:
    cargo +nightly fmt --all {{ ARGS }}

# Format C/C++ source files and headers
[group("maintenance")]
[unix]
format-cpp:
    #!/usr/bin/env zsh
    clang-format -i ./apps/**/**.{cpp,hpp}
    clang-format -i ./core/**/**.h

# Lint all crates in the workspace
[group("maintenance")]
lint *ARGS:
    cargo clippy --all-targets {{ ARGS }}

# Lint the eframe app with the wasm target
[group("maintenance")]
lint-wasm *ARGS:
    cargo clippy -p gb-eframe --target wasm32-unknown-unknown {{ ARGS }}


# Lint and fix all crates in the workspace, then format
[group("maintenance")]
fix *ARGS: (lint "--fix" ARGS) format

# Update all project dependencies (cargo and vcpkg)
# Requires cargo-edit
[group("maintenance")]
update:
    cargo upgrade -i --exclude wgpu # From cargo-edit
    cargo update
    vcpkg x-update-baseline

# Run the eframe app
[group("development")]
run *ARGS:
    cargo run -p gb-eframe -- {{ ARGS }}

# Run the libretro core with RetroArch in debug mode. macOS only
[group("development")]
[macos]
run-retroarch-debug *ARGS:
    cargo build -p gb-libretro
    /Applications/RetroArch.app/Contents/MacOS/RetroArch --libretro ./target/debug/libgb_libretro.dylib {{ ARGS }}

# Run the libretro core with RetroArch in release mode. macOS only
[group("development")]
[macos]
run-retroarch-release *ARGS:
    cargo build -p gb-libretro --release
    /Applications/RetroArch.app/Contents/MacOS/RetroArch --libretro ./target/release/libgb_libretro.dylib {{ ARGS }}

# Run the eframe app with the bundled bootrom
[group("development")]
run-with-bootrom *ARGS:
    cargo run -p gb-eframe --features bundled-bootrom -- {{ ARGS }}

# Run tests for all crates in the workspace
[group("development")]
test *ARGS:
    cargo test {{ ARGS }}
