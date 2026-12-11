#!/usr/bin/env bash
set -euo pipefail

repo_root="$(cd "$(dirname "${BASH_SOURCE[0]}")/../.." && pwd)"
test_root="$(mktemp -d)"
trap 'rm -rf -- "$test_root"' EXIT
coverage_script="${COVERAGE_SCRIPT:-$repo_root/scripts/check_coverage.sh}"

coverage_json="$test_root/coverage.json"
cat > "$coverage_json" <<EOF
{
  "data": [
    {
      "files": [
        {
          "filename": "$repo_root/src/example.rs",
          "summary": {
            "lines": {"count": 6.0, "covered": 3.0, "percent": 50.0}
          },
          "segments": [
            [1, 1, 1, true, true, false],
            [2, 1, 0, true, true, false],
            [3, 1, 1, true, true, false],
            [4, 1, 0, true, true, false],
            [5, 1, 0, true, true, false],
            [6, 1, 1, true, true, false],
            [7, 1, 0, true, false, false],
            [8, 1, 0, false, true, false],
            [9, 1, 0, true, true, true],
            [10, 1, 0, false, true, false],
            ["unknown", 1, 0, true, true, false]
          ]
        }
      ],
      "totals": {
        "lines": {"count": 6.0, "covered": 3.0, "percent": 50.0}
      }
    }
  ]
}
EOF

output="$test_root/output.log"
"$coverage_script" \
  --threshold 40 \
  --input-json "$coverage_json" >"$output"

grep --extended-regexp --quiet 'Name +Stmts +Miss +Cover +Missing' "$output"
grep --fixed-strings --quiet 'src/example.rs' "$output"
grep --extended-regexp --quiet 'src/example.rs.*2, 4-5, unknown' "$output"
if grep --extended-regexp --quiet 'src/example.rs.*(7|8|9|10)' "$output"; then
  printf '%s\n' 'selector included a segment excluded by the fixture conditions' >&2
  exit 1
fi
grep --fixed-strings --quiet 'TOTAL' "$output"
grep --fixed-strings --quiet 'Coverage check: PASS (>= 40%)' "$output"

fail_output="$test_root/fail.log"
if "$coverage_script" \
  --threshold 90 \
  --input-json "$coverage_json" >"$fail_output" 2>&1; then
  printf '%s\n' 'expected coverage below threshold to fail' >&2
  exit 1
fi
grep --fixed-strings --quiet 'Coverage check: FAIL (< 90%)' "$fail_output"

for invalid_threshold in 0 100.1; do
  threshold_output="$test_root/threshold-$invalid_threshold.log"
  if "$coverage_script" \
    --threshold "$invalid_threshold" \
    --input-json "$coverage_json" >"$threshold_output" 2>&1; then
    printf 'expected threshold %s to fail validation\n' "$invalid_threshold" >&2
    exit 1
  fi
  grep --fixed-strings --quiet \
    'ERROR: coverage threshold must be greater than 0 and at most 100' \
    "$threshold_output"
done

invalid_json="$test_root/invalid.json"
printf '%s\n' '{"data":[]}' > "$invalid_json"
if "$coverage_script" --input-json "$invalid_json" >"$test_root/invalid.log" 2>&1; then
  printf '%s\n' 'expected invalid coverage data to fail' >&2
  exit 1
fi
grep --fixed-strings --quiet \
  'ERROR: coverage data is missing the expected cargo-llvm-cov JSON sections' \
  "$test_root/invalid.log"

printf '%s\n' 'coverage renderer fixtures passed'
