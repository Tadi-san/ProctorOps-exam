#!/usr/bin/env bash
set -euo pipefail

ROOT="$(cd "$(dirname "$0")/.." && pwd)"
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
    bash -lc "cargo check -p frontend && cargo test -p backend --tests --no-run"
else
  echo "[run_tests] Neither cargo nor docker is available in PATH" >&2
  exit 1
fi
