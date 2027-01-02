# Application layer

The application layer owns boundary contracts and use-case coordination. It depends inward on domain types and outward only through ports; it does not import concrete infrastructure adapters.

## DTOs

`crates/application/request-dtos` owns inbound request DTOs, while
`crates/application/response-dtos` owns the corresponding response DTOs:

- `DiscoverReviewCandidatesRequest` / `DiscoverReviewCandidatesResponse`
- `PlanReviewRequest` / `PlanReviewResponse`
- `ExecuteReviewRequest` / `ExecuteReviewResponse`
- `ReviewRequest` / `ReviewResponse`

The discovery pair is JSON-string contract/test scaffolding with no service implementation. The planning and execution pairs have service implementations, but no production runtime path currently invokes them. `ReviewRequest` and `ReviewResponse` are the active one-shot review boundary.

## Inbound ports

`crates/application/ports-inbound` declares four inbound contracts:

- `ReviewPort` — active; `services::ReviewService` implements it.
- `DiscoverReviewCandidatesPort` — declared, not production-wired.
- `PlanReviewPort` — implemented by `services::PlanReviewService`, but not production-wired.
- `ExecuteReviewPort` — implemented by `services::ExecuteReviewService`, but not production-wired.

The primitive-facing active adapter has this exact signature:

```rust
pub fn execute_review(
    port: &dyn ReviewPort,
    repository: String,
    pull_request_number: u64,
    title: String,
    diff: String,
) -> Result<String, ReviewApplicationError>
```

It constructs `ReviewRequest`, calls `ReviewPort::execute`, and extracts the text from `ReviewResponse`. `ports-inbound` depends on `ports-outbound` for `LlmError` in its application error boundary; that dependency does not make the inbound layer an infrastructure consumer.

## Outbound ports

`crates/application/ports-outbound` owns three external capability contracts:

- `LlmPort::request_completion(LlmRequest) -> Result<LlmResponse, LlmError>`
- `GitHostPort::fetch_pull_request(&NonEmptyText, &NonEmptyText, &PullRequestId) -> Result<GitPullRequest, GitHostError>`
- `VcsPort::clone_repository`, `show_differences`, and `pull_latest_commit`, each returning `VcsCommandOutput` or `VcsError`.

The successful values are domain entities, value objects, or exchange wrappers. Infrastructure implements these contracts; the application layer does not know the concrete adapters.

## Active service path

`services::ReviewService` is the production implementation of `ReviewPort`. It converts `ReviewRequest` into `LlmRequest`, calls `LlmPort`, requires a normal stop completion with content, and returns `ReviewResponse`.

```text
presentation primitives
        |
        v
ports_inbound::execute_review
        |
        v
services::ReviewService -> ports_outbound::LlmPort -> infrastructure/llm
        |
        v
plain text
```

The current service does not fetch a Git-host pull request, use VCS, parse structured findings, persist a review, or coordinate multiple agents. See [interaction](interaction.md) and the [canonical architecture](../architecture.md).
