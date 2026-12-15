# Changelog

This project follows Semantic Versioning. Each published release should include tested Windows and Linux artifacts.

## [Unreleased]

### Added
- Drag empty Studio canvas space to pan the workflow viewport; node dragging remains available, with the gesture hint translated in English, German, and Russian.

### Fixed
- Bound workflow and settings imports by the bytes actually read, reject oversized embedded workflows, and write settings/workflow exports through a temporary sibling file before replacing the destination.
- Clear an invalid embedded workflow after recovery so it does not trigger the same recovery warning on every launch.

## [2.3.0] - 2026-12-02

### Added
- A reference-inspired native Studio shell with grouped, color-coded node cards, distinct node icons, clearer connection ports, selectable links, and a dedicated connection inspector.
- Eight coordinated appearance themes, thirteen canvas patterns (including Matrix Rain and Hearts & Sparkles), adjustable background/glow intensity, pausable background motion, grid snapping, animated edge markers, and an optional CRT overlay; all new preferences have backwards-compatible serde defaults.
- Focus-aware palette shortcuts (`1`–`8`), separate immediate/smooth mouse-move action choices, and quick wait-duration presets.
- Added a translated sample workflow that only moves the pointer and waits; users must explicitly press Start before anything runs.

### Changed
- Studio rendering now uses centralized theme tokens for panel, canvas, node, status, and connection colors; the accent palette and custom color picker continue to preview immediately, and animated canvas motion can be paused without a phase jump.
- Updated native Rust dependencies to `rfd 0.18.0`, `global-hotkey 0.10.0`, and `env_logger 0.11.12`; Linux and Windows CI pass on the combined update.
- Improved the desktop header/navigation and added explicit ready/needs-attention status under the workflow canvas.
- Expanded English, German, and Russian labels and updated the documented Studio interactions and appearance settings.

### Fixed
- Restored the Automation Studio's separate vertical node palette, graph canvas, and properties inspector; compact widths preserve usable space for the canvas.
- Added click-empty-to-clear selection, Escape to cancel a pending connection, and Delete/Backspace to remove the selected non-terminal node without deleting its terminal node or leaving dangling links.
- Added direct workflow file export coverage for successful JSON round-trips and invalid-graph handling.

## [2.2.0] - 2026-11-05

### Added
- A versioned graph runtime with validation, typed variables, comparisons, bounded repeats, explicit loop ends, and a cancellable background execution API.
- A validated importer for the supplied Autoflow Designer 1.0 JSON actions, plus time-based mouse movement and deterministic fake-host runtime tests.
- Automation Studio with a draggable connected graph canvas, node palette, editable action/control-node inspector, workflow import/export, persistent draft, and pre-run graph validation.
- Studio can represent 256 legacy actions plus its terminal node without truncation; disabled legacy steps are not accidentally activated during migration.
- Safe palette insertion on unambiguous end paths and explicit UI messaging for invalid graphs and the separate Classic sequence editor.
- A clickable accent-color palette and custom color picker with immediate theme preview.

### Fixed
- Theme and accent changes now update the active application visuals immediately and persist as expected.

## [2.1.0] - 2026-11-04

### Added
- Connected, numbered flow nodes in the action editor and a dedicated mouse-move action with editable screen coordinates.
- Real held-key support for modifier combinations such as `Ctrl+A`; keys are released in reverse order after each press.
- Validated JSON import/export for settings, with limits on sequence size and action durations.
- A standalone, checksum-verified Windows x64 executable asset in addition to the portable ZIP.

### Changed
- Updated GitHub Actions and compatible Rust dependencies after cross-platform CI verification.
- Clarified the flow editor's ordering, repeat behavior, and keyboard-combination syntax in all built-in locales.
- Made sequence action controls wrap cleanly in narrow windows and localized settings-file validation errors.

## [2.0.0] - 2026-11-03

### Added
- Independent Rust desktop application alongside the preserved Python app.
- Ordered action sequences that combine mouse clicks, key presses, text entry, and waits.
- Repeat-until-stopped and finite sequence cycles, reorderable steps, and per-action delays.
- English default UI with German and Russian translations and JSON-based language extensions.
- Dark/light themes and a user-selected accent color.
- User-configurable global start/stop hotkeys, including modifier combinations.
- Per-user JSON settings and Linux/Windows CI/release packaging.

### Fixed
- Sequence waits can be stopped without waiting for the full configured delay.
- Held mouse buttons and keyboard keys are released when a stop request arrives.
- Mouse and keyboard actions execute serially in one sequence worker rather than racing in separate threads.

[2.3.0]: https://github.com/Mr1Err0r1/Keyboard-Clicker/releases/tag/v2.3.0
[2.2.0]: https://github.com/Mr1Err0r1/Keyboard-Clicker/releases/tag/v2.2.0
[2.0.0]: https://github.com/Mr1Err0r1/Keyboard-Clicker/releases/tag/v2.0.0
