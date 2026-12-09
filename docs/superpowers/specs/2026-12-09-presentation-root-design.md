# Presentation and Root Composition Design

This design defines the presentation adapters, root composition, and opt-in
llama.cpp integration test for the next workspace batches.

## Scope

Add three independent presentation workspace crates:

- `demiurge-presentation-cli` exposes a clap-driven `review` command.
- `demiurge-presentation-daemon` exposes a long-running request loop for daemon
  deployments.
- `demiurge-presentation-tui` renders review requests and responses with
  ratatui.

Complete the root crate as the composition root. It constructs infrastructure
adapters, injects them into the application review service, and selects the
presentation mode. The root remains the only crate that knows concrete
infrastructure types.

## Architecture

Presentation crates depend on `demiurge-application` only. Each adapter drives
the existing `ReviewPort` inbound contract and translates user-facing input
into `ReviewRequest` values. They do not construct LLM or Git-host clients and
do not contain domain lifecycle logic.

The root crate depends on application, infrastructure, and presentation crates.
It reads endpoint configuration from environment variables, constructs
`OpenAiCompatibleLlm` and `ForgejoGitHost`, creates `ReviewService`, and passes
the service to the selected presentation adapter. The application service
remains unaware of transport, terminal, or process concerns.

The first CLI command accepts repository, pull-request number, title, and diff
arguments and prints the returned review content. The daemon uses a simple
line-oriented stdin loop so it can run under a supervisor without requiring a
web framework. The TUI uses a small ratatui state machine with a submit action
and a response view; the review service is still injected behind `ReviewPort`.

## Data flow

```mermaid
flowchart LR
    User[CLI / daemon / TUI] --> Adapter[Presentation adapter]
    Adapter --> ReviewPort[Application ReviewPort]
    ReviewPort --> ReviewService[ReviewService]
    ReviewService --> LlmPort[Application LlmPort]
    LlmPort --> Llm[llama.cpp or compatible endpoint]
    Root[Root composition] -. injects .-> Adapter
    Root -. constructs .-> Llm
```

## Error handling

Presentation adapters return user-readable errors to the root rather than
terminating from library code. The root maps command failure to a nonzero
process exit. Daemon request failures are reported per line and do not
terminate the loop; malformed input is rejected before invoking the
application port. TUI failures are rendered in the status area and remain
recoverable through quit.

## Testing and verification

Each presentation crate has integration tests under its `tests/integration.rs`
entrypoint, with child modules under `tests/integration/`. The tests use fake
`ReviewPort` implementations where appropriate. The root has a composition
integration test that launches the real binary against a local HTTP fixture. A
separate opt-in live integration test launches the root binary against the
configured `DEMIURGE_LLM_ENDPOINT`; it is excluded from ordinary runs unless
`DEMIURGE_LLAMA_CPP_E2E=1` is set. That test asserts successful process exit and
non-empty stdout; it does not inspect provider-side logs.

Every crate batch is validated with the repository `just ci` gate plus its
focused tests, formatting, Clippy, and Semgrep checks before its PR is opened.
