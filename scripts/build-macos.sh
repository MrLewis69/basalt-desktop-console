#!/usr/bin/env bash
# macOS release build script for Basalt Desktop.
#
# Builds the desktop binary in the chosen profile, stages helper binaries,
# and verifies the output (size + SHA-256). Mirrors scripts/build-windows.ps1.
#
# Usage:
#   scripts/build-macos.sh [-p release|desktop] [--skip-stage]
#
# Prerequisites: Xcode command line tools (xcode-select --install) and Rust
# via rustup. For the full distributable (.app bundle + DMG), use
# `cargo xtask dist` instead of this script.
set -euo pipefail
# Navigate to repo root. Prefer a git checkout; fall back to the script's own
# location so it also works from a source archive (no .git present).
if repo_root="$(git rev-parse --show-toplevel 2>/dev/null)"; then
  cd "$repo_root"
else
  script_dir="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
  cd "$(dirname "$script_dir")"
fi

PROFILE="release"
SKIP_STAGE=0
while [[ $# -gt 0 ]]; do
  case "$1" in
    -p|--profile)
      if [[ $# -lt 2 ]]; then echo "option $1 requires a value" >&2; exit 2; fi
      PROFILE="$2"; shift 2 ;;
    --skip-stage) SKIP_STAGE=1; shift ;;
    -h|--help) echo "Usage: scripts/build-macos.sh [-p release|desktop] [--skip-stage]"; exit 0 ;;
    *) echo "unknown option: $1" >&2; exit 2 ;;
  esac
done
if [[ "$PROFILE" != "release" && "$PROFILE" != "desktop" ]]; then
  echo "profile must be 'release' or 'desktop' (got '$PROFILE')" >&2
  exit 2
fi

echo "Basalt Desktop macOS Build"
echo "=========================="
echo "Profile: $PROFILE"
echo "Repo:    $(pwd)"
echo ""

echo "Checking prerequisites..."
if ! command -v cargo >/dev/null 2>&1; then
  echo "  [FAIL] cargo not found. Install Rust via rustup: https://rustup.rs" >&2
  exit 1
fi
echo "  [OK]   $(cargo --version)"
if ! xcode-select -p >/dev/null 2>&1; then
  echo "  [WARN] Xcode command line tools not found. Run: xcode-select --install"
fi

version=$(sed -nE 's/^version[[:space:]]*=[[:space:]]*"([^"]+)".*/\1/p' Cargo.toml | head -1)
if [[ -n "$version" ]]; then
  echo "  [OK]   Version: $version"
else
  echo "  [WARN] Could not read version from Cargo.toml"
  version="unknown"
fi

if [[ "$SKIP_STAGE" -eq 1 ]]; then
  echo ""
  echo "Skipping staging (--skip-stage)"
else
  echo ""
  echo "Staging helper binaries..."
  cargo xtask stage
  echo "  [OK]   Helpers staged"
fi

echo ""
echo "Building ($PROFILE)..."
if [[ "$PROFILE" == "desktop" ]]; then
  cargo build --profile desktop -p basalt-desktop
else
  cargo build --release -p basalt-desktop
fi

if [[ "$PROFILE" == "desktop" ]]; then
  exe="target/desktop/basalt-desktop"
else
  exe="target/release/basalt-desktop"
fi
if [[ ! -f "$exe" ]]; then
  echo "  [FAIL] Build output not found: $exe" >&2
  exit 1
fi

size_bytes=$(wc -c < "$exe" | tr -d '[:space:]')
size_mb=$(awk "BEGIN {printf \"%.2f\", $size_bytes/1048576}")
if command -v shasum >/dev/null 2>&1; then
  hash=$(shasum -a 256 "$exe" | awk '{print $1}')
else
  hash=$(sha256sum "$exe" | awk '{print $1}')
fi
built=$(date -r "$exe" '+%Y-%m-%d %H:%M:%S' 2>/dev/null || echo "unknown")

echo "  [OK]   Build complete"
echo ""
echo "Output:"
echo "  Path:   $exe"
echo "  Size:   $size_mb MB"
echo "  SHA256: $hash"
echo "  Built:  $built"
echo ""
echo "Done."