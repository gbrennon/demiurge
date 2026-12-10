# Demiurge task runner
# Requires: cargo, just, rustfmt, clippy

set shell := ["bash", "-eu", "-o", "pipefail", "-c"]

# Show available recipes.
default:
    @just --list

# Build every workspace package.
build:
    ./scripts/build.sh

# Run all tests with a visible coverage report.
test *args:
    ./scripts/check_coverage.sh {{args}}

# Run tests without coverage for fast local iteration.
test-local:
    ./scripts/run_tests.sh

# Test coverage report rendering with focused fixtures.
test-scripts:
    ./tests/scripts/check_coverage_test.sh

# Run Clippy with warnings denied.
lint:
    ./scripts/check_lint.sh

# Run all local CI checks.
ci: fmt-check test-scripts test lint build lint-workflows

# Format the workspace, optionally forwarding cargo fmt arguments.
fmt *args:
    cargo fmt {{args}}

# Check formatting without modifying files.
fmt-check:
    ./scripts/check_format.sh

# Generate and print coverage, optionally accepting --threshold or --input-json.
coverage *args:
    ./scripts/check_coverage.sh {{args}}

# Validate Forgejo workflow syntax.
lint-workflows:
    ./scripts/check_workflows.sh
# Run architecture and dependency rules with Semgrep.
semgrep:
    semgrep scan --config .semgrep --error .

# Install the Rust components and coverage tool used by CI.
tools:
    ./scripts/setup_rust.sh true

# Remove build artifacts.
clean:
    cargo clean
