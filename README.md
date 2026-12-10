# demiurge — Multi-Agent PR Review Orchestrator

> [!NOTE]
> If you are viewing this repository elsewhere, please be aware that it may be
> a read-only mirror. The original repository lives on Codeberg:
> [https://codeberg.org/gbrennon/demiurge](https://codeberg.org/gbrennon/demiurge).

> *"The Demiurge: an overarching entity that evaluates, transforms, and
> elevates raw code into architectural purity."*

demiurge is an autonomous, multi-agent pull request review orchestrator under
active construction in Rust.

The current executable performs a one-shot review through the configured LLM
adapter. Multi-agent orchestration, multi-turn finding tracking, issue
conversion, and suggestion management are planned capabilities rather than
completed runtime behavior.

Sub-agents are intended to:

- plan a review
- search for bugs, security flaws, and architectural violations
- analyze code quality

The current application boundary returns review text; structured findings are
not yet persisted into the domain aggregate.

---

## Audiovisual inspiration & Conceptual Architecture

In *Æon Flux*, the **Demiurge** represents a higher-dimensional force capable
    of evaluating complex reality and bringing about fundamental transformation.

demiurge applies this concept to software engineering governance.

It treats pull requests not as static code diffs, but as evolving iterations of
    state.

Through multi-turn analysis, demiurge tracks findings across review turns
and updates their status as:
- new/open
- resolved
- regressed

Users can convert non-blocking findings into issues or dismiss them. Blocking
findings remain active until resolved.

## Domain workspace

The domain model is organized as independently reviewable workspace crates:

- `demiurge-domain-errors` defines domain failures.
- `demiurge-domain-value-objects` defines validated domain values.
- `demiurge-domain-entities` defines entities owned by aggregates.
- `demiurge-domain-aggregates` defines aggregate roots and lifecycle behavior.

Dependencies point inward from aggregates to entities, value objects, and errors.
The domain crates contain business behavior only; persistence, transport, CLI,
and agent integrations belong in outer layers.

See the [domain crates architecture map](docs/domain-crates.md) for navigable
ASCII diagrams covering crate dependencies, aggregate ownership, application
interactions, and the current open boundaries.

## Testing

The workspace uses Cargo's default integration-test discovery. Each crate with
integration or end-to-end coverage has one `tests/integration.rs` entrypoint,
which loads modules from `tests/integration/mod.rs`. The individual test files
are nested below that directory so Cargo treats the entrypoint as one
integration-test target.

Run the complete workspace suite with:

```text
cargo test --workspace --all-targets
```
The canonical local task commands are:

| Command | Purpose |
| --- | --- |
| `just test-local` | Run workspace tests without coverage |
| `just test` or `just coverage` | Run tests and print coverage |
| `just lint` | Run Clippy with warnings denied |
| `just semgrep` | Run architecture and dependency rules |
| `just build` | Build every workspace package |
| `just ci` | Run formatting, coverage, lint, build, and workflow checks |

The root end-to-end test that contacts a live llama.cpp-compatible server is
opt-in:

```text
DEMIURGE_LLAMA_CPP_E2E=1 cargo test --workspace --all-targets
```

It uses `DEMIURGE_LLM_ENDPOINT` when set and otherwise the configured default
endpoint. Without `DEMIURGE_LLAMA_CPP_E2E=1`, that test exits without contacting
the server.
