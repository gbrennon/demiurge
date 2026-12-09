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
  if ! command -v curl >/dev/null 2>&1; then
    printf 'ERROR: curl is required to install rustup.\n' >&2
    exit 1
  fi

  rustup_installer="$(mktemp)"
  trap 'rm -f "$rustup_installer"' EXIT
  curl -fsSL --proto '=https' --tlsv1.2 https://sh.rustup.rs -o "$rustup_installer"
  sh "$rustup_installer" -y --default-toolchain stable --profile minimal
fi

cargo_bin="${CARGO_HOME:-$HOME/.cargo}/bin"
export PATH="$cargo_bin:$PATH"
if [ -n "${GITHUB_PATH:-}" ]; then
  printf '%s\n' "$cargo_bin" >> "$GITHUB_PATH"
fi

if ! command -v rustup >/dev/null 2>&1; then
  printf 'ERROR: rustup installation did not provide rustup on PATH.\n' >&2
  exit 1
fi

rustup component add rustfmt clippy

if [ "$coverage_requested" = true ] && ! command -v cargo-llvm-cov >/dev/null 2>&1; then
  cargo install cargo-llvm-cov --locked --version "${CARGO_LLVM_COV_VERSION:-0.9.2}"
fi
