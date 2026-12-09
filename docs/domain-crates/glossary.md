# Architecture glossary

[Back to Domain crates](../domain-crates.md) · [Detailed domain behavior](../demiurge-domain.md)

These terms describe the current architecture. Terms marked **open** require a
domain decision before they should be treated as implemented concepts.

## Aggregate root

The boundary through which an aggregate's state changes are requested.
`PullRequest` is the current root.

## Entity

A domain object with identity, owned by an aggregate. `Review` and
`ReviewFinding` are current entities.

## Value object

An immutable, validated value defined by its contents, such as `ReviewId`,
`FindingStatus`, or `NonEmptyText`.

## Domain error

A business-rule failure represented by `DomainError` and a specific error-kind
value.

## Application service

Coordinates a use case and calls ports; it does not implement infrastructure.

## Port

A boundary contract owned by the inner/application side. `LlmPort` is an
outbound example.

## Adapter

An outer-layer implementation of a port, such as an LLM or Git integration.

## LLM exchange value

Provider-neutral application data represented by primitive `LlmRequest` and
`LlmResponse` DTOs. These are not domain entities.

## Reviewer

The identity associated with a submitted review, currently represented by
`ReviewerId`.

## Agent

**Open.** A proposed domain entity with role, capabilities, and lifecycle. It
currently has no aggregate owner.

## Review agent

**Open.** README language for specialized sub-agents; it is not yet formally
mapped to `Reviewer`, `Agent`, or an aggregate.

## Naming rule

Use `Review` and `Reviewer` for persisted review-domain concepts. Use LLM
exchange terminology for provider-boundary values. Do not use `Agent` as a
synonym for both a persisted domain actor and an LLM protocol message until the
ownership and lifecycle decision is complete.
