#!/usr/bin/env bash
set -euo pipefail

coverage_requested="${1:-false}"
if [ "$#" -gt 1 ]; then
  printf 'Usage: %s [true|false]\n' "$0" >&2
  exit 2
fi

case "$coverage_requested" in
  true|false) ;;
  *)
    printf 'ERROR: coverage flag must be true or false, got %s\n' "$coverage_requested" >&2
    exit 2
    ;;
esac

if ! command -v rustup >/dev/null 2>&1; then
  printf 'ERROR: rustup is required to install rustfmt and clippy.\n' >&2
  exit 1
fi

rustup component add rustfmt clippy

if [ "$coverage_requested" = true ] && ! command -v cargo-llvm-cov >/dev/null 2>&1; then
  cargo install cargo-llvm-cov --locked --version "${CARGO_LLVM_COV_VERSION:-0.9.2}"
fi
