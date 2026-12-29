# Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.0.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [0.1.5] - 2026-12-29

### Added
- Embedded console on Linux via wry WebKitGTK (X11 child webview; falls back to the browser pane under Wayland)
- Console tab in Engine page embedding the engine's web console via wry (WebView2 on Windows, WKWebView on macOS, WebKitGTK on Linux X11)
- Windows release build script (`scripts/build-windows.ps1`) with version detection, helper staging, and output verification
- macOS release build script (`scripts/build-macos.sh`) with version detection, helper staging, and output verification; works from a git checkout or source archive
- MoE prefill animation in experts map (cosmetic only — simulates rotating layer/expert patterns)
- Dense weights sweep animation
- Engine-busy notice surfaced in UI
- Panic logging with backtrace to `panic.log`
- WebView2 build detached to foreground task to prevent re-entrancy crash
- Console pane hidden under menus to prevent layering issues
- Preview pane guarded against re-entrant builds

### Fixed
- Console build flag reset, host/IPv6 URL hardening, panic hook
- WebView2 re-entrancy crash in gpui async context (detached build to foreground task)
- Manager `server` stream event merge: now preserves `port`, `command`, `health`, and `engine` fields
- Two stale test assertions updated (dense-map expectation, expert-map presence)

### Changed
- `state.rs` now merges each `server` event into the last full status instead of replacing it
- Navigation allowed only to engine origin; new windows and downloads denied; devtools off in release builds

## [0.1.2] - 2026-12-27

### Added
- Initial release with embedded engine web console

---

**Note:** The MoE prefill animation is cosmetic only. The engine computes per-prompt expert routing internally, but that data is not emitted on the console channel the desktop reads. The animation simulates rotating patterns as a visual placeholder and does not reflect real routing decisions.
