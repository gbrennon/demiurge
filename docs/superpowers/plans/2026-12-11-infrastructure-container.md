# Infrastructure Container Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use
> superpowers:subagent-driven-development or superpowers:executing-plans.
> Steps use checkbox syntax for tracking.

**Goal:** Add the workspace container crate, TOML settings loader, and application
provider methods.

**Architecture:** `Container` selects concrete adapters and returns application
ports/services. Concrete types remain private to the crate. `ContainerError` is the
public construction error required by the composition crate.

## Task 1: Add the workspace crate

**Files:**
- Modify: `Cargo.toml`
- Create: `crates/demiurge-infrastructure-container/Cargo.toml`
- Create: `crates/demiurge-infrastructure-container/src/lib.rs`

- [ ] Add the workspace member and dependencies on application, LLM, Git-host,
  `base64`, `fernet`, `rusqlite`, `serde`, `sha2`, `thiserror`, and `toml`.
- [ ] Declare private `container`, `credentials`, `errors`, `settings`, and
  `sqlite_cipher` modules.
- [ ] Export only `Container` and its public construction error `ContainerError`.
- [ ] Run `cargo metadata --no-deps --format-version 1`; expect the new package.
- [ ] Commit with `feat: add infrastructure container crate`.

## Task 2: Parse TOML settings

**Files:**
- Create: `crates/demiurge-infrastructure-container/src/settings.rs`
- Modify: `crates/demiurge-infrastructure-container/src/errors.rs`
- Modify: `crates/demiurge-infrastructure-container/src/lib.rs`

**Private interface:**

```rust
Settings::load(path: impl AsRef<Path>) -> Result<Settings, ContainerError>
```

Private schema:

```toml
[llm]
endpoint = "http://127.0.0.1:8080"
model = "default"

[git_host]
endpoint = "https://codeberg.org"
```

- [ ] Add `#[cfg(test)]` tests beside `Settings` for valid, missing-file, and
  invalid-TOML cases using temporary paths.
- [ ] Run `cargo test -p demiurge-infrastructure-container`; expect compilation
  failure because settings are absent.
- [ ] Deserialize private structs and map I/O/TOML failures to `ContainerError`.
- [ ] Rerun package tests; expect all settings tests to pass.

## Task 3: Build application providers

**Files:**
- Create: `crates/demiurge-infrastructure-container/src/container.rs`
- Modify: `crates/demiurge-infrastructure-container/src/lib.rs`
- Create: `crates/demiurge-infrastructure-container/tests/integration.rs`
- Create: `crates/demiurge-infrastructure-container/tests/integration/mod.rs`
- Create: `crates/demiurge-infrastructure-container/tests/integration/container.rs`

**Public interfaces:**

```rust
Container::from_settings_path(path: impl AsRef<Path>)
    -> Result<Container, ContainerError>
Container::provide_llm(&self) -> Box<dyn LlmPort>
Container::provide_git_host(&self) -> Box<dyn GitHostPort>
Container::provide_review_service(&self) -> ReviewService
```

- [ ] Write integration tests for public construction using temporary settings.
  Set a generated `DEMIURGE_ENCRYPTION_KEY` only for the test process.
- [ ] Run the container integration test; expect compilation failure because
  `Container` is absent.
- [ ] Build `OpenAiCompatibleLlm` for `provide_llm`.
- [ ] Build `ForgejoGitHost` with the credential database at
  `$XDG_CONFIG_HOME/demiurge/credentials.sqlite3`, falling back to
  `~/.config/demiurge/credentials.sqlite3`.
- [ ] Read `DEMIURGE_ENCRYPTION_KEY` when opening credentials; missing or empty
  key is a `ContainerError` and no credential fallback is attempted.
- [ ] Build `ReviewService::new(self.provide_llm())` for the service provider.
- [ ] Rerun the integration test; expect all provider tests to pass.
- [ ] Commit with `feat: add TOML-backed container providers`.

## Self-review

Private settings and credentials are unit-tested in their modules; public
`Container` and `ContainerError` behavior is tested externally. XDG path and
external-key failures are explicit.
