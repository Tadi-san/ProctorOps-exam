#!/usr/bin/env bash
set -euo pipefail

ROOT="$(cd "$(dirname "$0")" && pwd)"
cd "$ROOT"

if command -v cargo >/dev/null 2>&1; then
  echo "[run_tests] Using local cargo toolchain"
  cargo check -p frontend
  cargo test -p backend --tests --no-run
elif command -v docker >/dev/null 2>&1; then
  echo "[run_tests] Local cargo not found; running tests in rust:latest container"
  docker run --rm \
    -v "$ROOT":/workspace \
    -w /workspace \
    rust:latest \
    bash -lc 'set -euo pipefail
      CARGO_BIN="$(command -v cargo || true)"
      if [ -z "$CARGO_BIN" ]; then
        for p in /usr/local/cargo/bin/cargo /root/.cargo/bin/cargo; do
          if [ -x "$p" ]; then
            CARGO_BIN="$p"
            break
          fi
        done
      fi
      if [ -z "$CARGO_BIN" ]; then
        echo "[run_tests] cargo is not available inside rust:latest" >&2
        exit 1
      fi
      "$CARGO_BIN" check -p frontend
      "$CARGO_BIN" test -p backend --tests --no-run'
else
  echo "[run_tests] Neither cargo nor docker is available in PATH" >&2
  exit 1
fi
