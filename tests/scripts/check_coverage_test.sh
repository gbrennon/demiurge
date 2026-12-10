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
            "lines": {"count": 6, "covered": 3, "percent": 50.0}
          },
          "segments": [
            [1, 1, 1, true, true, false],
            [2, 1, 0, true, true, false],
            [3, 1, 1, true, true, false],
            [4, 1, 0, true, true, false],
            [5, 1, 0, true, true, false],
            [6, 1, 1, true, true, false]
          ]
        }
      ],
      "totals": {
        "lines": {"count": 6, "covered": 3, "percent": 50.0}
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
grep --fixed-strings --quiet '2, 4-5' "$output"
grep --fixed-strings --quiet 'TOTAL' "$output"
grep --fixed-strings --quiet 'Coverage check: PASS (>= 40%)' "$output"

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
