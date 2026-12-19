# Application interaction

This page details the active one-shot review seam. The [canonical architecture](../architecture.md) owns the complete workspace/runtime matrix; this page does not restate it.

## Active flow

Presentation adapters pass primitive values to the inbound adapter. Only `ports-inbound` constructs and consumes the active DTO pair:

```text
cli / daemon / compatibility tui
              |
              | repository: String, pull_request_number: u64,
              | title: String, diff: String
              v
+-------------------------------+
| ports_inbound::execute_review |
+---------------+---------------+
                |
                | ReviewRequest / ReviewResponse
                v
+-------------------------------+
| ReviewPort                    |
| services::ReviewService       |
+---------------+---------------+
                |
                | ReviewModelRequest
                v
+-------------------------------+
| ports_outbound::ReviewModelPort |
+---------------+---------------+
                v
+-------------------------------+
| OpenAiCompatibleLlm              |
+---------------+---------------+
                |
                | ReviewModelResponse content
                v
        plain-text response
```

`ReviewService`, `PlanReviewService`, and `ExecuteReviewService` reject completions without the normal `stop` finish reason or without text content. Successful responses are returned through their inbound DTOs.

## Declared versus active contracts

`ReviewPort` and `ReviewModelPort` participate in the one-shot production path above. `PlanReviewService` and `ExecuteReviewService` are the production application services for their corresponding inbound ports; the discover port and DTO are declared contracts without a service implementation. All model access delegates through `ReviewModelPort`. `PullRequestPort` and `RepositoryPort` remain constructible outbound capabilities for future workflow inputs.

## Open boundary

The workflow services currently treat the inbound JSON strings as opaque application data. No parser maps LLM text into `PullRequest`, `Review`, or `ReviewFinding`; review persistence and multi-agent orchestration remain separate follow-up boundaries.
