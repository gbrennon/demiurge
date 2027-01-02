#!/usr/bin/env bash
set -euo pipefail

readonly config_file=".ast/rules"
readonly fixture_root=".ast/rules/tests/crates"

production_output="$(mktemp)"
if ! semgrep scan --config "$config_file" --exclude "$fixture_root" --error . >"$production_output" 2>&1; then
    cat "$production_output"
    rm -f "$production_output"
    exit 1
fi
cat "$production_output"
if ! grep -Eq 'Targets scanned: [1-9][0-9]*' "$production_output"; then
    printf 'ERROR: production Semgrep scan reported no targets.\n' >&2
    rm -f "$production_output"
    exit 1
fi
rm -f "$production_output"

temp_dir="$(mktemp -d)"
trap 'rm -rf "$temp_dir"' EXIT
mkdir -p "$temp_dir/.ast/rules" "$temp_dir/crates"
cp ".ast/rules/architecture.yml" "$temp_dir/.ast/rules/original.yml"
cp -R "$fixture_root/." "$temp_dir/crates/"
cat >"$temp_dir/.ast/rules/target-probe.yml" <<'EOF'
rules:
  - id: semgrep-target-probe
    languages:
      - generic
    message: "Target probe"
    severity: INFO
    pattern-regex: '\b\B'
EOF

fixture_count=0
fixture_failed=0
while IFS= read -r fixture; do
    relative_fixture="${fixture#"$temp_dir/"}"
    expected_ids="$(grep -oE '(ruleid|ok): [^[:space:]]+' "$fixture" | sed -E 's/^(ruleid|ok): //' | sort -u | tr '\n' ' ' || true)"
    if [ -z "${expected_ids// }" ]; then
        continue
    fi
    fixture_count=$((fixture_count + 1))

    selected_config="$temp_dir/.ast/rules/selected.yml"
    awk -v wanted_ids="$expected_ids" '
        BEGIN {
            split(wanted_ids, ids)
            for (i in ids) {
                wanted[ids[i]] = 1
            }
        }
        /^rules:$/ { print; next }
        /^  - id: / {
            rule_id = $0
            sub(/^  - id: /, "", rule_id)
            keep = (rule_id in wanted)
        }
        keep { print }
    ' "$temp_dir/.ast/rules/original.yml" >"$selected_config"
    awk '
        /^    paths:$/ { skipping = 1; next }
        skipping && /^    patterns:$/ { skipping = 0 }
        !skipping { print }
    ' "$selected_config" >"$temp_dir/.ast/rules/fixture.yml"

    printf '\n=== Semgrep fixture: %s ===\n' "$relative_fixture"
    if ! (
        cd "$temp_dir"
        semgrep --test --config .ast/rules/fixture.yml "$relative_fixture"
    ); then
        fixture_failed=1
    fi
done < <(find "$temp_dir/crates" -type f \( -name '*.rs' -o -name '*.toml' \) ! -path '*/tests/*' ! -name 'legal-fake.rs' ! -name 'legal-outbound-implementation.rs' -exec grep -El '(ruleid|ok):' {} + | sort -u)

legal_fixture_count=0
legal_fixture_failed=0
while IFS= read -r fixture; do
    legal_fixture_count=$((legal_fixture_count + 1))
    relative_fixture="${fixture#"$temp_dir/"}"
    legal_output="$temp_dir/legal-$legal_fixture_count.log"
    printf '\n=== Semgrep legal fake: %s ===\n' "$relative_fixture"
    if ! (
        cd "$temp_dir"
        semgrep scan --no-git-ignore --config .ast/rules/original.yml --error "$relative_fixture"
    ) >"$legal_output" 2>&1; then
        legal_fixture_failed=1
    fi
    cat "$legal_output"
    target_output="$legal_output"
    if [[ "$relative_fixture" == */tests/* ]]; then
        target_output="$temp_dir/target-$legal_fixture_count.log"
        if ! (
            cd "$temp_dir"
            semgrep scan --no-git-ignore --config .ast/rules/target-probe.yml "$relative_fixture"
        ) >"$target_output" 2>&1; then
            legal_fixture_failed=1
        fi
        cat "$target_output"
    fi
    if ! grep -Eq 'Targets scanned: [1-9][0-9]*' "$target_output"; then
        printf 'ERROR: expected a positive Semgrep target count for %s.\n' "$relative_fixture" >&2
        legal_fixture_failed=1
    fi
done < <(find "$temp_dir/crates" -type f \( \( -name 'legal-fake.rs' -o -name 'legal-outbound-implementation.rs' \) ! -path '*/tests/*' -o -path '*/presentation/cli/tests/inbound-implementation.rs' -o -path '*/application/services/tests/legal-fake.rs' \) | sort)

if [ "$fixture_count" -eq 0 ] || [ "$legal_fixture_count" -eq 0 ]; then
    printf 'ERROR: Semgrep fixture mode discovered no annotated Rust fixtures.\n' >&2
    exit 1
fi
if [ "$fixture_failed" -ne 0 ] || [ "$legal_fixture_failed" -ne 0 ]; then
    printf 'ERROR: one or more Semgrep fixture tests failed.\n' >&2
    exit 1
fi
if ! python3 scripts/check_application_architecture.py; then
    printf 'ERROR: application architecture structure check failed.\n' >&2
    exit 1
fi
