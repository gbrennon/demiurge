# Presentation and Root Composition Implementation Plan

> **For agentic workers:** Use `subagent-driven-development` or
> `executing-plans` to implement this plan task by task. Steps use checkboxes.

**Goal:** Add CLI, daemon, and TUI presentation crates, complete root dependency
injection, and verify a real llama.cpp review path.

**Architecture:** Presentation crates depend only on
`demiurge-application` and drive its `ReviewPort`. The root constructs
`OpenAiCompatibleLlm`, `ForgejoGitHost`, and `ReviewService`, then selects one
presentation adapter. No `common`, `shared`, or `helper` crate is introduced;
reusable abstractions belong in the lower application layer with a domain name.

**Tech Stack:** Rust 2024, Cargo workspaces, clap 4, ratatui 0.29,
crossterm 0.28, serde_json, ureq, and tiny_http fixtures.

## Global Constraints

- Presentation crates depend on `demiurge-application` only.
- The root is the only crate that knows concrete infrastructure types.
- Library adapters return errors; they never call `std::process::exit`.
- The llama.cpp test is opt-in and never uses the network in ordinary CI.
- Use one focused commit per changed file and run `just ci` per PR.

---

## Task 1: CLI presentation crate

**Files:**

- Create `crates/demiurge-presentation-cli/Cargo.toml`.
- Create `crates/demiurge-presentation-cli/src/lib.rs`.
- Create `crates/demiurge-presentation-cli/src/cli.rs`.
- Create `crates/demiurge-presentation-cli/src/error.rs`.
- Create `crates/demiurge-presentation-cli/src/cli_tests.rs`.
- Modify the root `Cargo.toml` workspace members.

**Interfaces:**

- Consumes `ReviewPort` and `ReviewRequest`.
- Produces `Cli::try_parse_from`, `execute<I, P>`, and `CliError`.

### Test-first steps

- [ ] Write a parser test using `Cli::try_parse_from(["demiurge", "review",
  "--repository", "acme/demo", "--pull-request", "7", "--title",
  "Improve review", "--diff", "@@ -1 +1 @@"])` and assert all fields.
- [ ] Write an execution test with a fake `ReviewPort`; assert output is
  `"approved\n"` and the request number is `7`.
- [ ] Run `cargo test -p demiurge-presentation-cli`; expect missing crate/API
  compilation errors.

### Implementation steps

- [ ] Add the manifest dependency:

```toml
[dependencies]
clap = { version = "4", features = ["derive"] }
demiurge-application = { path = "../demiurge-application" }
```

- [ ] Define `Cli` with one `Review(ReviewArgs)` subcommand. Fields are
  `repository: String`, `pull_request: u64`, `title: String`, and `diff: String`.
- [ ] Implement `ReviewArgs::to_request` with
  `ReviewRequest::new(repository, pull_request, title, diff)`.
- [ ] Implement `execute<I, P>(args, port) -> Result<String, CliError>` where
  `I: IntoIterator<Item = String>` and `P: ReviewPort + ?Sized`. Parse args,
  call `port.execute`, and return `format!("{}\n", response.content())`.
- [ ] Map clap and application failures into `CliError`; do not terminate.

### Verification and commit

- [ ] Run focused tests, `cargo fmt --all -- --check`, Clippy, and Semgrep.
- [ ] Commit each changed file separately, then run `just ci`.

## Task 2: Daemon presentation crate

**Files:**

- Create `crates/demiurge-presentation-daemon/Cargo.toml`.
- Create `crates/demiurge-presentation-daemon/src/lib.rs`.
- Create `crates/demiurge-presentation-daemon/src/daemon.rs`.
- Create `crates/demiurge-presentation-daemon/src/error.rs`.
- Create `crates/demiurge-presentation-daemon/src/daemon_tests.rs`.
- Modify the root `Cargo.toml` workspace members.

**Interfaces:**

- Consumes `ReviewPort` and `ReviewRequest`.
- Produces `Daemon::run<R: BufRead, W: Write>(&self, input: R, output: W)`.

### Test-first steps

- [ ] Write a test for one tab-delimited line:
  `repository<TAB>number<TAB>title<TAB>diff`; assert one output line and one
  fake-port call.
- [ ] Write a malformed-line test; assert an error line and zero port calls.
- [ ] Run `cargo test -p demiurge-presentation-daemon`; expect missing symbols.

### Implementation and verification

- [ ] Add only `demiurge-application` as a dependency.
- [ ] Implement `Daemon::run` with `BufRead::lines` and `splitn(4, '\t')`.
  Parse exactly four fields, construct `ReviewRequest`, call the port, and write
  either response text or `error: <message>\n`.
- [ ] Continue after request-level parse/application failures; return I/O
  failures to the caller.
- [ ] Run tests, format, Clippy, Semgrep, and `just ci`.
- [ ] Commit each changed file separately.

## Task 3: TUI presentation crate

**Files:**

- Create `crates/demiurge-presentation-tui/Cargo.toml`.
- Create `crates/demiurge-presentation-tui/src/lib.rs`.
- Create `crates/demiurge-presentation-tui/src/model.rs`.
- Create `crates/demiurge-presentation-tui/src/render.rs`.
- Create `crates/demiurge-presentation-tui/src/model_tests.rs`.
- Modify the root `Cargo.toml` workspace members.

**Interfaces:**

- Consumes `ReviewPort` and `ReviewRequest`.
- Produces `TuiModel::submit`, `TuiModel::status`, and
  `render(&TuiModel, &mut ratatui::Frame)`.

### Test-first steps

- [ ] Write model tests for idle, submitted, response, and error states.
  Assert state values and response text, not terminal escape sequences.
- [ ] Run `cargo test -p demiurge-presentation-tui`; expect missing symbols.

### Implementation and verification

- [ ] Add `ratatui`, `crossterm`, and `demiurge-application` dependencies.
- [ ] Implement `TuiModel` with the four review input strings and a
  `TuiStatus` enum. Its `submit(&dyn ReviewPort)` stores response or error.
- [ ] Implement rendering with a title, input summary, and response/status
  paragraph. Keep terminal setup and event polling outside the model.
- [ ] Run tests, format, Clippy, Semgrep, and `just ci`.
- [ ] Commit each changed file separately.

## Task 4: Root composition

**Files:**

- Modify the root `Cargo.toml` dependencies and workspace members.
- Modify root `src/main.rs`.
- Create root `src/composition.rs`.
- Create root `tests/composition.rs`.

**Interfaces:**

- Consumes `OpenAiCompatibleLlm`, `ForgejoGitHost`, presentation crates, and
  `ReviewService`.
- Produces `CompositionRoot::from_environment()` and binary modes
  `review`, `daemon`, and `tui`.

### Test-first steps

- [ ] Write a local HTTP fixture that returns an OpenAI-compatible completion.
- [ ] Write a composition test that constructs the real LLM adapter graph,
  sends a `ReviewRequest` through its `ReviewPort`, and asserts returned text.
- [ ] Run `cargo test --test composition`; expect missing root symbols.

### Implementation steps

- [ ] Read `DEMIURGE_LLM_ENDPOINT`, defaulting to
  `http://127.0.0.1:8080`, and `DEMIURGE_LLM_MODEL`, defaulting to `default`.
- [ ] Read `DEMIURGE_GIT_HOST_ENDPOINT`, defaulting to `https://codeberg.org`,
  and optional `DEMIURGE_GIT_HOST_TOKEN`.
- [ ] Construct both concrete infrastructure adapters and retain the Git-host
  adapter in the composition root. Inject the LLM adapter into `ReviewService`.
- [ ] Dispatch `review` to the CLI adapter, `daemon` to the line loop, and
  `tui` to the TUI event loop. Convert failures to a nonzero result in `main`.

### Verification and commit

- [ ] Run root tests, `just ci`, format, Clippy, and Semgrep.
- [ ] Commit each changed file separately.

## Task 5: Opt-in llama.cpp VHS-like test

**Files:**

- Create root `tests/llama_cpp_review.rs`.
- Modify root `Cargo.toml` only if a test dependency is needed.

**Interfaces:**

- Consumes the built `demiurge` binary and the configured endpoint.
- Produces a deterministic opt-in transcript assertion.

### Test-first steps

- [ ] Return early unless `DEMIURGE_LLAMA_CPP_E2E=1`.
- [ ] Read `DEMIURGE_LLM_ENDPOINT`, defaulting to
  `http://192.168.0.2:8080`.
- [ ] Invoke `env!("CARGO_BIN_EXE_demiurge")` with the CLI review arguments
  and assert successful exit plus nonempty stdout.
- [ ] Run without the marker:
  `cargo test --test llama_cpp_review -- --nocapture`.
  Expected: skip without contacting the network.
- [ ] Run against the configured server:

```sh
DEMIURGE_LLAMA_CPP_E2E=1 \
DEMIURGE_LLM_ENDPOINT=http://192.168.0.2:8080 \
cargo test --test llama_cpp_review -- --nocapture
```

Expected: the root process exits zero and emits nonempty review text. If the
endpoint is unavailable, report that external blocker rather than weakening the
assertion.

### Final verification and PR sequence

- [ ] Run the final root `just ci` gate and record the exact tested head SHA.
- [ ] Commit the e2e test separately and open the root/integration PR.
- [ ] Open one PR per presentation crate, then one root/integration PR.
- [ ] For each PR, wait for Forgejo checks, inspect automated reviews and
  inline comments, fix confirmed findings, rerun checks, and merge only when
  review and CI are green.
- [ ] Merge infrastructure PRs before the root PR so dependencies resolve from
  `main`.
