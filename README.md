# demiurge — Multi-Agent PR Review Orchestrator

> [!NOTE]
> If you are viewing this repository elsewhere, please be aware that it may be
> a read-only mirror. The original repository lives on Codeberg:
> [https://codeberg.org/gbrennon/demiurge](https://codeberg.org/gbrennon/demiurge).

> *"The Demiurge: an overarching entity that evaluates, transforms, and
> elevates raw code into architectural purity."*

demiurge is an autonomous, multi-agent pull request review orchestrator built
    in Rust.

Inspired by the cosmic entity in *Æon Flux*, demiurge transforms standard
    single-pass code reviews into a structured, multi-turn, multi-phase
    review lifecycle.

Instead of shallow syntax checking, demiurge deploys a specialized sub-agent
    engineering squad responsible to review pull requests, manage issues and
    suggestions.

Sub-agents will:
- plan a review
- search for bugs, security flaws and architectural violations
- analyze quality of code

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
