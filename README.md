# demiurge — Multi-Agent PR Review Orchestrator

> *"The Demiurge: an overarching entity that evaluates, transforms, and
> elevates raw code into architectural purity."*

> [!NOTE]
> If you are viewing this repository elsewhere, please be aware that it may be
> a read-only mirror. The original repository lives on Codeberg:
> [https://codeberg.org/gbrennon/demiurge](https://codeberg.org/gbrennon/demiurge).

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
- new
- resolved
- regressed

Users can convert non-blocking findings into issues or dismiss them. Blocking
findings remain active until resolved.
