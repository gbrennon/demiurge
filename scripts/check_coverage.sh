#!/usr/bin/env bash
set -euo pipefail

readonly DEFAULT_THRESHOLD="${COVERAGE_THRESHOLD:-80}"
coverage_json="target/coverage.json"
threshold="$DEFAULT_THRESHOLD"
run_coverage=true

usage() {
  printf 'Usage: %s [--threshold PERCENT] [--input-json PATH]\n' "$0"
}

threshold_is_valid() {
  [[ "$1" =~ ^[0-9]+([.][0-9]+)?$ ]] &&
    awk -v threshold="$1" 'BEGIN { value = threshold + 0; exit !(value > 0 && value <= 100) }'
}

coverage_passes() {
  awk -v percent="$1" -v minimum="$2" 'BEGIN { exit !(percent + 0 >= minimum + 0) }'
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

if ! threshold_is_valid "$threshold"; then
  printf 'ERROR: coverage threshold must be greater than 0 and at most 100, got %s.\n' "$threshold" >&2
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
total_lines="$(jq -r '(.data[0].totals.lines.count // 0) | tonumber | floor' "$coverage_json")"
total_covered="$(jq -r '(.data[0].totals.lines.covered // 0) | tonumber | floor' "$coverage_json")"
total_percent="$(jq -r '.data[0].totals.lines.percent // 0' "$coverage_json")"

if [ "$file_count" -eq 0 ] || [ "$total_lines" -eq 0 ]; then
  printf 'ERROR: coverage data contains no executable lines; refusing to report success.\n' >&2
  exit 1
fi

rows_file="$(mktemp)"
trap 'rm -f "$rows_file"' EXIT
while IFS=$'\t' read -r raw_path lines covered percent raw_missing_lines; do
  case "$raw_path" in
    "$PWD"/*) display_path="${raw_path#"$PWD"/}" ;;
    *) display_path="$raw_path" ;;
  esac
  missing=$((lines - covered))
  missing_ranges=""
  if [ -n "$raw_missing_lines" ]; then
    IFS=',' read -r -a missing_lines <<< "$raw_missing_lines"
    range_start=""
    range_end=""
    for line in "${missing_lines[@]}"; do
      if [[ ! "$line" =~ ^[0-9]+$ ]]; then
        if [ -n "$range_start" ]; then
          if [ "$range_start" -eq "$range_end" ]; then
            range="$range_start"
          else
            range="$range_start-$range_end"
          fi
          if [ -n "$missing_ranges" ]; then
            missing_ranges+=", "
          fi
          missing_ranges+="$range"
          range_start=""
          range_end=""
        fi
        if [ -n "$missing_ranges" ]; then
          missing_ranges+=", "
        fi
        missing_ranges+="$line"
      elif [ -z "$range_start" ]; then
        range_start="$line"
        range_end="$line"
      elif [ "$line" -eq $((range_end + 1)) ]; then
        range_end="$line"
      else
        if [ "$range_start" -eq "$range_end" ]; then
          range="$range_start"
        else
          range="$range_start-$range_end"
        fi
        if [ -n "$missing_ranges" ]; then
          missing_ranges+=", "
        fi
        missing_ranges+="$range"
        range_start="$line"
        range_end="$line"
      fi
    done
    if [ -n "$range_start" ]; then
      if [ "$range_start" -eq "$range_end" ]; then
        range="$range_start"
      else
        range="$range_start-$range_end"
      fi
      if [ -n "$missing_ranges" ]; then
        missing_ranges+=", "
      fi
      missing_ranges+="$range"
    fi
  fi
  # rows_file layout: path, lines, missing, percent, and missing ranges.
  printf '%s\t%s\t%s\t%s\t%s\n' "$display_path" "$lines" "$missing" "$percent" "$missing_ranges" >> "$rows_file"
done < <(
  jq -r '
    .data[0].files[]
    | select(((.summary.lines.count // 0) | tonumber) > 0)
    | [
        .filename,
        ((.summary.lines.count // 0) | tonumber | floor),
        ((.summary.lines.covered // 0) | tonumber | floor),
        .summary.lines.percent,
        ([
          (.segments // [])[]
          | select(.[2] == 0 and .[3] == true and .[4] == true and .[5] == false)
          | .[0]
        ] | unique | join(","))
      ]
    | @tsv
  ' "$coverage_json"
)

if [ ! -s "$rows_file" ]; then
  printf 'ERROR: coverage data contains no per-file executable lines; refusing to report success.\n' >&2
  exit 1
fi

name_width="$(awk -F '\t' '{ if (length($1) > max) max = length($1) } END { print (max < 4 ? 4 : max) }' "$rows_file")"
missing_width="$(awk -F '\t' '{ if (length($5) > max) max = length($5) } END { print (max < 7 ? 7 : max) }' "$rows_file")"
separator="$(printf '%*s' $((name_width + missing_width + 25)) '' | tr ' ' '-')"
printf '\n%-*s %7s %6s %7s %-*s\n' "$name_width" 'Name' 'Stmts' 'Miss' 'Cover' "$missing_width" 'Missing'
printf '%s\n' "$separator"
# Keep this field order synchronized with the writer above.
sort "$rows_file" | while IFS=$'\t' read -r display_path lines missing percent missing_ranges; do
  printf '%-*s %7s %6s %6.1f%% %-*s\n' "$name_width" "$display_path" "$lines" "$missing" "$percent" "$missing_width" "$missing_ranges"
done
printf '%s\n' "$separator"
printf '%-*s %7s %6s %6.1f%% %*s\n' "$name_width" 'TOTAL' "$total_lines" "$((total_lines - total_covered))" "$total_percent" "$missing_width" ''
printf '\nCoverage check: '
if coverage_passes "$total_percent" "$threshold"; then
  printf 'PASS (>= %s%%)\n' "$threshold"
else
  printf 'FAIL (< %s%%)\n' "$threshold"
  exit 1
fi
