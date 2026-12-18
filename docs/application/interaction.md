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
                | LlmRequest
                v
+-------------------------------+
| ports_outbound::LlmPort       |
+---------------+---------------+
                v
+-------------------------------+
| OpenAiCompatibleLlm           |
+---------------+---------------+
                |
                | LlmResponse content
                v
        plain-text response
```

`ReviewService` rejects completions without the normal `stop` finish reason or without text content. A successful response is returned as plain text to the originating presentation adapter.

## Declared versus active contracts

`ReviewPort` and `LlmPort` participate in the production path above. `DiscoverReviewCandidatesPort`, `PlanReviewPort`, and `ExecuteReviewPort`, together with their JSON-string DTO pairs, are declared/tested contracts without production service implementations. `GitHostPort` and `VcsPort` are constructible outbound capabilities, but the active review flow does not call them.

## Open boundary

No parser currently maps LLM text into `PullRequest`, `Review`, or `ReviewFinding`; no review persistence or multi-agent orchestration occurs. Fetching a pull request from Forgejo and obtaining repository data through VCS remain separate, unconnected capabilities.
