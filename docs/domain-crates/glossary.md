# Architecture glossary

[Back to Domain crates](../domain-crates.md) · [Detailed domain behavior](../demiurge-domain.md)

These terms describe the current architecture. Terms marked **open** require a
domain decision or runtime connection before the related capability is complete.

## Aggregate root

The boundary through which an aggregate's state changes are requested.
`PullRequest` is the current root, while nested entities also expose immutable
copy-returning transition methods.

## Entity

A domain object with identity, owned by an aggregate. `Review` and
`ReviewFinding` are current entities. `Agent` is an implemented entity model
whose aggregate ownership remains open.

## Value object

An immutable, validated value defined by its contents, such as `ReviewId`,
`FindingStatus`, `NonEmptyText`, `LlmRequest`, or `LlmResponse`.

## Domain error

A business-rule failure represented by `DomainError` and a specific error-kind
value.

## Application service

Coordinates a use case and calls ports; it does not implement infrastructure.
`services::ReviewService` is the current application service.

## Inbound port

An application contract for a use case invoked by presentation. `ReviewPort`
is the current inbound port, and `ports-inbound::execute_review` is its
primitive-facing adapter.

## Outbound port

A domain-facing application contract for an external capability. `LlmPort`
and `GitHostPort` accept domain values and return domain success values wrapped
in port-owned `Result` errors.

## DTO

An application-boundary data-transfer object. `ReviewRequest` and
`ReviewResponse` live in `application/dtos` and are consumed only by
`application/ports-inbound`. Presentation adapters pass primitives instead of
constructing DTOs.

## Adapter

An outer-layer implementation of a port, such as an LLM or Git integration.
Concrete outbound-port adapters live in infrastructure.

## LLM exchange value

Provider-neutral domain exchange values represented by `LlmRequest` and
`LlmResponse` in `domain/value-objects`. They are not domain entities and do
not own review lifecycle state.

## Reviewer

The identity associated with a submitted review, currently represented by
`ReviewerId`.

## Agent

An implemented domain entity model with an identifier, role, capabilities, and
status. Its aggregate ownership and integration with the application review
flow are **open**. The current runtime does not orchestrate it.

## Review agent

**Open.** README language for specialized sub-agents; it is not yet formally
mapped to `Reviewer`, `Agent`, or an aggregate.

## Naming rule

Use `Review` and `Reviewer` for persisted review-domain concepts. Use LLM
exchange terminology for provider-boundary values. Do not use `Agent` as a
synonym for both a persisted domain actor and an LLM protocol message until the
ownership and lifecycle decision is complete.
