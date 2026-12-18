# Demiurge documentation

Use this index to navigate the current workspace architecture and runtime.

- [Canonical architecture](architecture.md) — workspace inventory, dependency rules, runtime path, contracts, configuration, and open boundaries.
- [Application layer](application/README.md) — DTOs, inbound and outbound ports, and services.
- [Application interaction](application/interaction.md) — the active one-shot review flow and declared-versus-active contracts.
- [Domain layer](domain/README.md) — domain crate map and navigation.
- [Domain behavior](domain/behavior.md) — entities, lifecycle transitions, value boundaries, and tests.
- [Infrastructure layer](infrastructure/README.md) — adapters and their runtime status.
- [Presentation layer](presentation/README.md) — composition, CLI, daemon, and compatibility TUI.
- [Development guide](development.md) — prerequisites, local recipes, CI distinctions, and opt-in integration tests.

The [project README](../README.md) is the user-facing entrypoint. This documentation describes the implementation that exists in the workspace; declared contracts are identified separately from the production path.
