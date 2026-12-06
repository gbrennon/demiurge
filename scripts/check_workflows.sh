#!/usr/bin/env bash
set -euo pipefail

readonly ACTIONLINT_VERSION="1.7.11"
readonly CONFIG_FILE=".actionlint.yaml"

if [ ! -f "$CONFIG_FILE" ]; then
  printf 'ERROR: missing %s\n' "$CONFIG_FILE" >&2
  exit 1
fi

workflow_files=(.forgejo/workflows/*.yml)
if [ ! -e "${workflow_files[0]}" ]; then
  printf 'ERROR: no Forgejo workflow files found under .forgejo/workflows/\n' >&2
  exit 1
fi

actionlint_bin=""
if command -v actionlint >/dev/null 2>&1; then
  actionlint_bin="$(command -v actionlint)"
else
  if ! command -v curl >/dev/null 2>&1 || ! command -v tar >/dev/null 2>&1; then
    printf 'ERROR: actionlint is not installed and curl/tar are unavailable for a temporary download.\n' >&2
    exit 1
  fi

  case "$(uname -m)" in
    x86_64) asset_arch="amd64" ;;
    aarch64|arm64) asset_arch="arm64" ;;
    *)
      printf 'ERROR: unsupported architecture: %s\n' "$(uname -m)" >&2
      exit 1
      ;;
  esac

  temp_dir="$(mktemp -d)"
  trap 'rm -rf "$temp_dir"' EXIT
  curl -fsSL --proto '=https' --tlsv1.2 \
    -o "$temp_dir/actionlint.tar.gz" \
    "https://github.com/rhysd/actionlint/releases/download/v${ACTIONLINT_VERSION}/actionlint_${ACTIONLINT_VERSION}_linux_${asset_arch}.tar.gz"
  tar -xzf "$temp_dir/actionlint.tar.gz" -C "$temp_dir" actionlint
  actionlint_bin="$temp_dir/actionlint"
fi

"$actionlint_bin" -config-file "$CONFIG_FILE" "${workflow_files[@]}"
