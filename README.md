# Keyboard Clicker

[![Build](https://github.com/Mr1Err0r1/Keyboard-Clicker/actions/workflows/build.yml/badge.svg?branch=main)](https://github.com/Mr1Err0r1/Keyboard-Clicker/actions/workflows/build.yml) [![License: MIT](https://img.shields.io/badge/License-MIT-blue.svg)](LICENSE)

A cross-platform mouse and keyboard automation tool. The repository preserves the original Python application and provides a separate native Rust desktop application for Windows and Linux.

## Downloads

Get stable, versioned builds from [GitHub Releases](https://github.com/Mr1Err0r1/Keyboard-Clicker/releases). Windows releases include a directly downloadable portable x64 `.exe` and a ZIP archive; Linux releases are x86_64 tarballs. SHA-256 sidecars are provided for the release files. Development builds are published as short-lived artifacts on the [Actions page](https://github.com/Mr1Err0r1/Keyboard-Clicker/actions) and are retained for 14 days.

The Windows executable is currently unsigned. Depending on Windows SmartScreen reputation and local policy, Windows may show a first-run warning. Use only releases from this repository and review the release checksums before running downloaded files.

## Rust application

The Rust app targets 64-bit Windows 10/11 and x86_64 Linux. The default interface language is English; German and Russian are included. The input worker runs separately from the UI and responds promptly to stop requests during waits.

### Build automation sequences

The default Automation Studio provides a grouped, color-coded node palette, a central graph canvas, and a selection-aware properties inspector.
Drag empty canvas space to pan the viewport; drag nodes to arrange the graph; click an output port and a target node to connect them; click a connection to select and delete it independently.
`1`–`5` add actions, `6`–`8` add flow-control nodes, `Esc` clears/cancels selection, and `Delete`/`Backspace` removes the selected node or link.
The palette can load a safe sample graph containing only pointer moves and waits; it never starts automation by itself.
The canvas supports grid snapping and optional animated connections. Add mouse clicks, immediate or smooth mouse movement, key presses and combinations (for example `Ctrl+A`), text entry, and timed waits.
Flow-control nodes support conditions, typed variables, and bounded repeat loops. Import/export validated workflow JSON, including supported Autoflow Designer 1.0 action graphs. Workflow imports are limited to 2 MiB and settings imports to 4 MiB; exports are staged before replacing the destination file.
Set a cycle delay and repeat count, or use `0` to continue until stopped. Mouse clicks support left, right, and middle buttons, single/double clicks, held clicks, and optional fixed screen coordinates.

Studio saves its graph draft automatically and can import/export validated JSON workflows. Graphs support up to 256 executable steps plus a terminal node; waits and holds are bounded to 24 hours each.
Studio and the Classic sequence editor keep separate workflows, which is called out in the UI; changing one does not silently overwrite the other.
Start is disabled until the graph validates, and the canvas shows whether the flow is ready or needs attention. Global hotkeys work when supported by the desktop session.
The automation runs in a separate worker; stop requests interrupt waits and held keys/buttons are released before the worker exits.

### Graph runtime foundation

The graph runtime validates flow structure, variable use, bounded loops, comparisons, node limits, cycle intervals, and cancellation. Autoflow Designer 1.0 JSON import is available through `keyboard_clicker::flow::import_autoflow_json`. Imported data is treated strictly as data: the runtime does not execute scripts, shell commands, or arbitrary code. The original linear sequence editor remains available as Classic mode for workflows kept there; it executes the Classic sequence rather than the Studio graph.

The default global hotkeys are F6 to start and F7 to stop. Change them in Appearance; single keys and modifier combinations such as `Ctrl+F6` are supported. The start and stop shortcuts must be different. Start and Stop buttons remain available in the window if the desktop session does not allow global shortcuts.

### Appearance, languages, and settings

Choose from eight coordinated themes (Midnight, Daylight, Cyberpunk, Terminal, Modern Glass, Synthwave, Arctic, and Kawaii), pick an accent from the color palette, or use the custom color picker and six-digit HEX field.
The Studio canvas offers thirteen backgrounds, including Matrix Rain and Hearts & Sparkles, with adjustable intensity, pausable background motion, animated connections, grid snapping, and an optional CRT overlay.
Theme and accent changes preview immediately; appearance settings are saved automatically and older settings files receive safe defaults.
To add a language, place a UTF-8 JSON file such as `pt-BR.json` in the `locales` folder under the app's configuration directory.
Use [`locales/en.json`](locales/en.json) as the key reference. Missing translation keys fall back to English; restart the app after adding a language.

Settings are stored in `settings.json` under `KeyboardClicker` in the current user's configuration directory: normally `%APPDATA%\KeyboardClicker` on Windows and `$XDG_CONFIG_HOME/KeyboardClicker` (usually `~/.config/KeyboardClicker`) on Linux. No administrator privileges are required.

### Platform notes

On Windows, use the x64 executable on Windows 10 or 11. On Linux, input simulation currently uses the X11 input path; Wayland-native behavior varies by compositor and may be restricted. Global hotkeys can also depend on desktop-session permissions. The published Linux tarball contains the application binary, not a copy of your system libraries.

### Build from source

Install Rust stable. On Ubuntu/Debian, install the native build dependencies:

```bash
sudo apt-get update
sudo apt-get install libgtk-3-dev libxdo-dev libx11-dev libxcb-shape0-dev libxcb-xfixes0-dev libwayland-dev pkg-config
```

Then run the quality checks and build:

```bash
cargo fmt --all -- --check
cargo test --locked
cargo clippy --all-targets --locked -- -D warnings
cargo build --release --locked
```

The binary is written to `target/release/keyboard-clicker` on Linux and `target/release/keyboard-clicker.exe` on Windows. GitHub Actions tests both systems. Pushing a semantic version tag such as `v2.3.0` builds the direct Windows x64 executable, a Windows ZIP, and a Linux x86_64 tarball, with SHA-256 sidecars, and attaches them to a GitHub Release. See [`CHANGELOG.md`](CHANGELOG.md) and the version-matched notes under [`.github/release-notes`](.github/release-notes).

## Repository layout

The active Rust application lives in `src/`; the preserved Python edition lives in `main.py` and `gui/`. Built-in translations are in `locales/`, production and concept artwork are under `assets/`, and GitHub automation/templates are under `.github/`. [`AGENTS.md`](AGENTS.md) is the concise architecture and workflow guide for AI coding agents.

## Original Python application

The existing Python files remain available and are not replaced by the Rust app. To run that edition:

```bash
python -m pip install -r requirements.txt
python main.py
```

## Contributing and security

Read [`CONTRIBUTING.md`](CONTRIBUTING.md) before opening a pull request. Please report security issues privately using the process in [`SECURITY.md`](SECURITY.md), rather than publishing exploit details in an issue.

## Inspiration and license

The Rust application is an independent implementation. It takes high-level product inspiration from [Blur Auto Clicker](https://github.com/Blur009/Blur-AutoClicker); it does not copy that project's source code or assets. This project is distributed under the MIT License; see [`LICENSE`](LICENSE).
