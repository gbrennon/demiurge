# Composition Root Migration Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use
> superpowers:subagent-driven-development or superpowers:executing-plans.
> Steps use checkbox syntax for tracking.

**Goal:** Add the presentation composition crate and make the root binary delegate
all mode wiring to it.

**Architecture:** The composition crate owns one `ReviewService`, current mode
dispatch, and terminal I/O. The root binary depends only on this crate.

## Task 1: Add the composition crate

**Files:**
- Modify: `Cargo.toml`
- Create: `crates/demiurge-presentation-composition/Cargo.toml`
- Create: `crates/demiurge-presentation-composition/src/lib.rs`
- Create: `crates/demiurge-presentation-composition/src/application.rs`
- Create: `crates/demiurge-presentation-composition/src/config_args.rs`

- [ ] Add the workspace member and dependencies on application, container, CLI,
  daemon, TUI, Clap, Crossterm, and Ratatui.
- [ ] Add private `application` and `config_args` modules and export `Application`.
- [ ] Define these public methods:

```rust
Application::from_args() -> Result<Application, CompositionError>
Application::run(self) -> Result<(), CompositionError>
```

- [ ] Commit with `feat: add presentation composition crate`.

## Task 2: Extract config arguments and dispatch modes

**Files:**
- Modify: `crates/demiurge-presentation-composition/src/config_args.rs`
- Modify: `crates/demiurge-presentation-composition/src/application.rs`
- Create: `crates/demiurge-presentation-composition/tests/integration.rs`
- Create: `crates/demiurge-presentation-composition/tests/integration/mod.rs`
- Create: `crates/demiurge-presentation-composition/tests/integration/application.rs`

**Interfaces:**

```rust
ConfigArgs::extract<I>(args: I)
    -> Result<(PathBuf, Vec<OsString>), CompositionError>
```

- [ ] Write tests for `--config PATH` before or after the mode, missing path,
  duplicate option, and review help without a settings file.
- [ ] Run the integration test; expect compilation failure because APIs are absent.
- [ ] Remove the global option before delegating remaining arguments to the CLI.
- [ ] Detect help before loading settings so `review --help` needs no config file.
- [ ] Construct one container and one `ReviewService` for normal execution.
- [ ] Route borrowed `&dyn ReviewPort` to CLI, daemon, and compatibility TUI.
- [ ] Move terminal setup, event loop, and restoration from `src/main.rs` without
  changing behavior.
- [ ] Rerun focused tests; expect all composition tests to pass.
- [ ] Commit with `feat: compose presentation handlers from container services`.

## Task 3: Migrate the root binary and fixtures

**Files:**
- Modify: `src/main.rs`
- Delete: `src/composition.rs`
- Modify: `Cargo.toml`
- Modify: `tests/integration/composition.rs`
- Modify: `tests/integration/llama_cpp_review.rs` if it uses old env wiring

- [ ] Update fixtures to create temporary TOML with LLM and Git-host settings,
  pass `--config`, and set a generated `DEMIURGE_ENCRYPTION_KEY` for the child
  process. Do not use `DEMIURGE_LLM_ENDPOINT` or a real credential database.
- [ ] Replace root `Application` and `mod composition` with the composition call.
  Remove root direct adapter, application, presentation, Crossterm, and Ratatui
  dependencies.
- [ ] Run `cargo test --test integration composition`; expect the real binary to
  route through the temporary HTTP server.
- [ ] Run `cargo run -- review --help`; expect success without config or network.
- [ ] Run malformed daemon input with a valid temporary config; expect
  `error: expected repository, number, title, and diff`.
- [ ] Commit with `refactor: route root execution through composition crate`.

## Task 4: Document and verify the migration

**Files:**
- Modify: `README.md`
- Modify: `docs/application-architecture.md`
- Create or modify: `docs/crates/demiurge-infrastructure-container.md`
- Create or modify: `docs/crates/demiurge-presentation-composition.md`

- [ ] Document `.config/demiurge/config.toml`, `--config`, and external
  `DEMIURGE_ENCRYPTION_KEY` without documenting token values.
- [ ] State that TUI settings management is deferred and current review-mode TUI
  behavior is compatibility-only.
- [ ] Run focused tests for container, Git-host, composition, and root integration.
- [ ] Run `cargo run -- review --help` and the malformed daemon input check.
- [ ] Run `just ci` and `just semgrep`; both must pass.
- [ ] Inspect the diff for direct root adapter dependencies or plaintext secrets.
- [ ] Commit with `docs: describe composition configuration boundaries`.

## Self-review

The tasks sequence crate setup, composition behavior, root migration, and final
verification. Existing handler behavior remains covered, and config parsing is
isolated before the service is built.
