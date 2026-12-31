#!/usr/bin/env bash
set -euo pipefail

# Package an application using rInstaller (Linux / macOS).
# Usage:
#   ./scripts/package.sh [manifest_path] [out_dir] [target_triple]
#
# Environment variables:
#   RINSTALLER_SIGNING_KEY   Optional hex-encoded Ed25519 private key
#   SKIP_BUILD=1             Skip rebuilding rpack, rinstaller-stub, and rinstaller-control

ROOT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
MANIFEST="${1:-rinstaller.toml}"
OUT_DIR="${2:-dist-rinstaller}"
TARGET="${3:-}"

RPACK="$ROOT_DIR/target/release/rpack"
STUB="$ROOT_DIR/target/release/rinstaller-stub"
CONTROL="$ROOT_DIR/target/release/rinstaller-control"

if [[ "${SKIP_BUILD:-0}" != "1" ]]; then
  echo "[rInstaller] Building release toolchain..."
  cargo build --manifest-path "$ROOT_DIR/Cargo.toml" --release -p rinstaller-packer
  cargo build --manifest-path "$ROOT_DIR/Cargo.toml" --release -p rinstaller-stub -p rinstaller-control --features gui
fi

ARGS=(
  build
  --manifest "$MANIFEST"
  --out-dir "$OUT_DIR"
  --stub "$STUB"
  --control "$CONTROL"
)

if [[ -n "$TARGET" ]]; then
  ARGS+=(--target "$TARGET")
fi

echo "[rInstaller] Packaging $MANIFEST -> $OUT_DIR ..."
"$RPACK" "${ARGS[@]}"
echo "[rInstaller] Done. Artifacts written to $OUT_DIR"
