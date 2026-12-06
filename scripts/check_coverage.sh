#!/usr/bin/env bash
set -euo pipefail

readonly DEFAULT_THRESHOLD="${COVERAGE_THRESHOLD:-80}"
coverage_json="target/coverage.json"
threshold="$DEFAULT_THRESHOLD"
run_coverage=true

usage() {
  printf 'Usage: %s [--threshold PERCENT] [--input-json PATH]\n' "$0"
}

while [ "$#" -gt 0 ]; do
  case "$1" in
    --threshold)
      [ "$#" -ge 2 ] || { printf 'ERROR: --threshold requires a value.\n' >&2; exit 2; }
      threshold="$2"
      shift 2
      ;;
    --input-json)
      [ "$#" -ge 2 ] || { printf 'ERROR: --input-json requires a path.\n' >&2; exit 2; }
      coverage_json="$2"
      run_coverage=false
      shift 2
      ;;
    --help|-h)
      usage
      exit 0
      ;;
    *)
      printf 'ERROR: unknown option: %s\n' "$1" >&2
      usage >&2
      exit 2
      ;;
  esac
done

if ! [[ "$threshold" =~ ^[0-9]+([.][0-9]+)?$ ]]; then
  printf 'ERROR: coverage threshold must be a non-negative number, got %s.\n' "$threshold" >&2
  exit 2
fi

if ! command -v jq >/dev/null 2>&1; then
  printf 'ERROR: jq is required to render the coverage report.\n' >&2
  exit 1
fi

if [ "$run_coverage" = true ]; then
  if ! command -v cargo-llvm-cov >/dev/null 2>&1; then
    printf 'ERROR: cargo-llvm-cov is required. Run `just tools` first.\n' >&2
    exit 1
  fi
  mkdir -p "$(dirname "$coverage_json")"
  printf '%s\n' 'Cleaning instrumented build artifacts...'
  cargo llvm-cov clean
  printf '%s\n' 'Running workspace coverage...'
  cargo llvm-cov --workspace --all-features --json --output-path "$coverage_json" --remap-path-prefix
fi

if [ ! -f "$coverage_json" ]; then
  printf 'ERROR: coverage data was not produced: %s\n' "$coverage_json" >&2
  exit 1
fi

if ! jq -e 'type == "object" and .data != null and (.data | length) > 0 and .data[0].files != null and .data[0].totals.lines != null' "$coverage_json" >/dev/null 2>&1; then
  printf 'ERROR: coverage data is missing the expected cargo-llvm-cov JSON sections: %s\n' "$coverage_json" >&2
  exit 1
fi

file_count="$(jq -r '.data[0].files | length' "$coverage_json")"
total_lines="$(jq -r '.data[0].totals.lines.count // 0' "$coverage_json")"
total_covered="$(jq -r '.data[0].totals.lines.covered // 0' "$coverage_json")"
total_percent="$(jq -r '.data[0].totals.lines.percent // 0' "$coverage_json")"

if [ "$file_count" -eq 0 ] || [ "$total_lines" -eq 0 ]; then
  printf 'ERROR: coverage data contains no executable lines; refusing to report success.\n' >&2
  exit 1
fi

rows_file="$(mktemp)"
trap 'rm -f "$rows_file"' EXIT
while IFS=$'\t' read -r raw_path lines covered percent; do
  case "$raw_path" in
    "$PWD"/*) display_path="${raw_path#"$PWD"/}" ;;
    *) display_path="$raw_path" ;;
  esac
  missing=$((lines - covered))
  printf '%s\t%s\t%s\t%s\n' "$display_path" "$lines" "$missing" "$percent" >> "$rows_file"
done < <(jq -r '.data[0].files[] | select((.summary.lines.count // 0) > 0) | [.filename, .summary.lines.count, .summary.lines.covered, .summary.lines.percent] | @tsv' "$coverage_json")

if [ ! -s "$rows_file" ]; then
  printf 'ERROR: coverage data contains no per-file executable lines; refusing to report success.\n' >&2
  exit 1
fi

name_width="$(awk -F '\t' '{ if (length($1) > max) max = length($1) } END { print (max < 4 ? 4 : max) }' "$rows_file")"
separator="$(printf '%*s' $((name_width + 31)) '' | tr ' ' '-')"
printf '\n%-*s %7s %6s %7s\n' "$name_width" 'Name' 'Lines' 'Miss' 'Cover'
printf '%s\n' "$separator"
sort "$rows_file" | while IFS=$'\t' read -r display_path lines missing percent; do
  printf '%-*s %7s %6s %6.1f%%\n' "$name_width" "$display_path" "$lines" "$missing" "$percent"
done
printf '%s\n' "$separator"
printf '%-*s %7s %6s %6.1f%%\n' "$name_width" 'TOTAL' "$total_lines" "$((total_lines - total_covered))" "$total_percent"
printf '\nCoverage check: '
if awk -v percent="$total_percent" -v minimum="$threshold" 'BEGIN { exit !(percent + 0 >= minimum + 0) }'; then
  printf 'PASS (>= %s%%)\n' "$threshold"
else
  printf 'FAIL (< %s%%)\n' "$threshold"
  exit 1
fi
