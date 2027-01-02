# Workspace architecture

This is the canonical architecture reference for the Demiurge workspace. It owns the workspace/runtime matrix, contract status, configuration boundary, and open implementation boundaries. Layer pages link here instead of repeating those claims.

## Workspace inventory

The workspace contains four crates in each architectural layer plus the thin root binary:

| Layer | Crate | Package | Responsibility |
| --- | --- | --- | --- |
| Domain | `crates/domain/errors` | `errors` | Domain error categories |
| Domain | `crates/domain/value-objects` | `value-objects` | Validated business values and provider/VCS exchange wrappers |
| Domain | `crates/domain/entities` | `entities` | Domain entities, including `GitPullRequest` |
| Domain | `crates/domain/aggregates` | `aggregates` | Aggregate roots and lifecycle behavior |
| Application | `crates/application/request-dtos` | `request-dtos` | Inbound request DTOs |
| Application | `crates/application/response-dtos` | `response-dtos` | Inbound response DTOs |
| Application | `crates/application/ports-inbound` | `ports-inbound` | Inbound contracts and primitive adapter |
| Application | `crates/application/ports-outbound` | `ports-outbound` | Domain-facing external capability contracts |
| Application | `crates/application/services` | `services` | `ReviewService` use-case coordination |
| Infrastructure | `crates/infrastructure/container` | `container` | Settings, credentials, and provider construction |
| Infrastructure | `crates/infrastructure/llm` | `llm` | OpenAI-compatible LLM adapter |
| Infrastructure | `crates/infrastructure/git-host` | `git-host` | Fetch-only Forgejo pull-request adapter |
| Infrastructure | `crates/infrastructure/vcs` | `vcs` | Git CLI adapter for clone, diff, and fast-forward pull |
| Presentation | `crates/presentation/composition` | `composition` | Runtime composition and mode dispatch |
| Presentation | `crates/presentation/cli` | `cli` | One-shot command-line presentation |
| Presentation | `crates/presentation/daemon` | `daemon` | Signed Forgejo webhook HTTP presentation |
| Presentation | `crates/presentation/tui` | `tui` | Compatibility terminal presentation |
| Root | `src/main.rs` | `demiurge` | Thin binary entrypoint |

## Allowed dependency direction

The architectural rule is inward dependency direction:

```text
presentation adapters -> application inbound contracts -> application services
application services -> application outbound contracts -> infrastructure adapters
application contracts -> domain types
```

Within the domain, aggregates may depend directly on entities, value objects, and errors; entities may depend on value objects and errors; value objects may depend on errors. This is an allowed direction, not an exclusive adjacent-only chain: the Cargo manifests contain direct aggregate/entity dependencies on lower-level crates too.

The [dependency-direction reference](architecture/dependency-direction.md) documents the rules and their exceptions. The diagrams there express architectural policy, not the exact transitive Cargo graph.

## Contract and implementation status

| Contract | Status | Implementation or use |
| --- | --- | --- |
| `ReviewPort` | **Active inbound contract** | `services::ReviewService` implements it; `ports_inbound::execute_review` calls it. |
| `WebhookReviewPort` | **Active inbound contract** | `services::WebhookReviewService` implements it; `ports_inbound::execute_webhook_review` calls it. |
| `DiscoverReviewCandidatesPort` | Declared, not production-wired | JSON-string request/response DTO pair is contract/test scaffolding; no service implementation. |
| `PlanReviewPort` | Declared, not production-wired | `services::PlanReviewService` implements it, but no production runtime invokes it. |
| `ExecuteReviewPort` | Declared, not production-wired | `services::ExecuteReviewService` implements it, but no production runtime invokes it. |
| `LlmPort` | **Active outbound contract** | `infrastructure::llm::OpenAiCompatibleLlm` implements it. |
| `GitHostPort` | Constructible, not runtime-connected | `ForgejoGitHost` implements fetch-only `fetch_pull_request`; review execution does not call it. |
| `VcsPort` | Constructible, not runtime-connected | `GitVcs` implements clone, diff, and fast-forward pull; review execution does not call it. |

The JSON DTO/port pairs are declared and tested as contracts. They are not evidence of a production review orchestration pipeline.

## Implemented runtime sequence

The one-shot review path is a synchronous LLM request. `src/main.rs` calls `composition::run()`, which constructs and runs `composition::Application`; composition extracts arguments and configuration, constructs a `Container`, and dispatches `review`, the signed Forgejo `daemon`, or compatibility `tui`. Daemon mode obtains `WebhookReviewService` and runtime settings from the container; the service coordinates the platform-review workflow and durable delivery state.

```text
src/main.rs
    |
    v
composition::run()
    |
    v
composition::Application
    |
    +--> cli / tui
    |       |
    |       | repository, pull-request number, title, diff primitives
    |       v
    |   ports_inbound::execute_review(..., pull_request_number: u64, ...)
    |
    +--> daemon
    |       |
    |       | signed Forgejo webhook primitives
    |       v
    |   ports_inbound::execute_webhook_review(...)
    |       |
    |       v
    |   services::WebhookReviewService
    |       |
    |       | platform review + durable delivery state
    |       v
    |   ports_outbound::{PlatformReviewPort, WebhookStatePort}
    |       |
    |       v
    |   platform review workflow
```

`ReviewService` requires a normal stop finish reason and completion content to be present. The current application returns provider text; it does not parse that text into a `PullRequest`, `Review`, or `ReviewFinding`.

## Configuration

- The default settings path is `.config/demiurge/config.toml`.
- `--config PATH` selects an alternate TOML settings path.
- `[llm]` supplies `endpoint` and `model`.
- `[git_host]` supplies the Git-host `endpoint`.
- `[daemon]` supplies `bind` and `path`.
- Each `[[repositories]]` entry supplies a configured Forgejo `owner/name`.
- `DEMIURGE_ENCRYPTION_KEY` is required for the encrypted credential store.
- `DEMIURGE_WEBHOOK_SECRET` is required when daemon runtime settings are requested and authenticates the raw webhook body.

`review --help` is handled before settings and credential loading.

## Open boundaries

The current review flow deliberately does **not**:

- fetch input from the Git host;
- use `VcsPort` during review execution;
- parse LLM text into `PullRequest`, `Review`, or `ReviewFinding` objects;
- persist reviews or findings; or
- orchestrate multiple agents.

See the [application layer](application/README.md), [application interaction](application/interaction.md), [domain layer](domain/README.md), [infrastructure layer](infrastructure/README.md), and [presentation layer](presentation/README.md) for focused references.
