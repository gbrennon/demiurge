# Presentation layer

Presentation crates adapt user/automation input to application inbound contracts. Ordinary presentation adapters consume inbound-port APIs and do not own application services. The composition root is the exception: it may import `infrastructure/container` to wire the runtime.

- [Composition](composition.md) — argument/config extraction, construction, and mode dispatch.
- [CLI](cli.md) — `review` command presentation.
- [Daemon](daemon.md) — signed Forgejo webhook HTTP presentation.
- [TUI](tui.md) — compatibility terminal presentation and environment inputs.

The [canonical architecture](../architecture.md) and [application interaction](../application/interaction.md) describe the common one-shot flow.
