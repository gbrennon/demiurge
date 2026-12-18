# Development guide

## Prerequisites

Install the tools used by the local recipes and CI:

- Rust toolchain with `cargo`, `rustfmt`, and `clippy`.
- `just`.
- `cargo-llvm-cov` for coverage.
- `jq` for coverage/report processing.
- Python and Semgrep for architecture checks.
- `actionlint` for Forgejo workflow validation. The setup path may use `curl` and `tar` to download it.

## Canonical local recipes

The [`Justfile`](../Justfile) is authoritative:

| Recipe | Purpose |
| --- | --- |
| `just test-local` | Fast workspace tests without coverage; use this for local iteration. |
| `just test` / `just coverage` | Run tests and render coverage. |
| `just test-scripts` | Test coverage-rendering scripts with focused fixtures. |
| `just fmt-check` | Check formatting without modifying files. |
| `just lint` | Run Clippy with warnings denied. |
| `just semgrep` | Run architecture and dependency rules plus annotated fixtures. |
| `just build` | Build workspace packages. |
| `just lint-workflows` | Validate Forgejo workflow syntax. |
| `just ci` | Run the local aggregate: formatting, Semgrep, script tests, tests, lint, build, and workflow checks. |

`just test-local` is the canonical fast test command. Do not substitute an opt-in live integration test for it.

## Local CI versus Forgejo CI

`just ci` runs the repository's local recipes in one command. The Forgejo `.forgejo/workflows/ci.yml` pipeline is a separate hosted workflow with validate, workflow-lint, test/coverage, and lint jobs, runner labels, and setup actions. Passing local `just ci` does not claim that hosted runner jobs have executed; hosted CI may exercise the same checks in a different environment.

## Opt-in llama.cpp integration test

The root end-to-end test does not contact a server unless explicitly enabled:

```text
DEMIURGE_LLAMA_CPP_E2E=1 \
DEMIURGE_LLAMA_CPP_ENDPOINT=http://127.0.0.1:8080 \
cargo test --workspace --all-targets
```

Set `DEMIURGE_LLAMA_CPP_ENDPOINT` to the intentionally available server. Leave `DEMIURGE_LLAMA_CPP_E2E` unset for normal local tests; documentation and architecture checks do not require network access.
