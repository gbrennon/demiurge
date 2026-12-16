# Application crates

[Back to the workspace architecture](../application-architecture.md)

[Domain crates](../domain-crates.md)

The application layer is split into four focused workspace crates under
`crates/application`. The split keeps DTO ownership at the inbound boundary,
keeps outbound contracts domain-facing, and isolates the use-case service from
presentation and infrastructure implementations.

## `dtos`

Path: `crates/application/dtos` · package: `dtos`

This crate contains the inbound `ReviewRequest` and `ReviewResponse` types,
including their constructors, accessors, derives, and prompt formatting. It is
consumed only by `ports-inbound`; presentation adapters and outbound ports do
not depend on this crate.

## `ports-inbound`

Path: `crates/application/ports-inbound` · package: `ports-inbound`

This crate owns the inbound `ReviewPort` contract and
`ReviewApplicationError`. Its primitive-facing adapter is:

```text
execute_review(
    &dyn ReviewPort,
    repository: String,
    pull_request: u64,
    title: String,
    diff: String,
) -> Result<String, ReviewApplicationError>
```

`execute_review` constructs `ReviewRequest`, invokes `ReviewPort`, and extracts
the response text from `ReviewResponse`. CLI, daemon, TUI, composition, and
the root binary pass primitive values and consume the returned `String`.

## `ports-outbound`

Path: `crates/application/ports-outbound` · package: `ports-outbound`

This crate owns the external capability contracts and port errors:

- `LlmPort::request_completion(LlmRequest) -> Result<LlmResponse, LlmError>`
- `GitHostPort::fetch_pull_request(&NonEmptyText, &NonEmptyText, &PullRequestId) -> Result<GitPullRequest, GitHostError>`

The request parameters and successful results are domain value objects,
domain entities, or domain exchange values. This crate may depend on domain
crates but never on `dtos`.

## `services`

Path: `crates/application/services` · package: `services`

This crate contains `ReviewService`, the sole production implementation of
`ReviewPort`. It converts inbound request data to domain `LlmRequest`, calls
`LlmPort`, validates the domain `LlmResponse`, and returns the inbound
`ReviewResponse`. It does not implement outbound ports or import concrete
infrastructure adapters.

## Current flow

The implemented use case is one request followed by one LLM completion:

```text
presentation primitive values
        |
        v
ports-inbound::execute_review
        |
        v
services::ReviewService
        |
        v
ports-outbound::LlmPort -> infrastructure/llm adapter
        |
        v
plain-text response
```

The service does not fetch a pull request from a Git host, parse structured
findings, persist a review, or coordinate multiple review agents. Those are
open or planned boundaries, not hidden application behavior.

The [workspace architecture map](../application-architecture.md) shows how
these crates connect to presentation and infrastructure.
