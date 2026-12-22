# `daemon`

Path: `crates/presentation/daemon` · package: `daemon`

The daemon is an HTTP adapter for Forgejo pull-request webhooks. It accepts `POST` requests at the configured `[daemon].path`, requires `Content-Type: application/json`, `X-Gitea-Event: pull_request`, a non-empty `X-Gitea-Delivery`, and a valid `X-Gitea-Signature` HMAC-SHA256 over the untouched request body.

The payload parser extracts only `action`, pull-request `number`, and `repository.full_name`, then passes primitive values to `ports_inbound::execute_webhook_review`. The application service reviews only `opened`, `reopened`, and `synchronize` actions. Other actions return `204`; a completed review returns `200`; malformed requests return `400`, invalid signatures `401`, wrong methods `405`, wrong paths `404`, and application failures `500`.

Delivery IDs are persisted by the outbound webhook-state adapter. Repeated or already-completed deliveries are acknowledged with `204` without starting a second review. Repository registrations come from `[[repositories]]` settings entries and are synchronized at startup.

Configure the listener in TOML and provide the signing secret externally:

```toml
[daemon]
bind = "127.0.0.1:8787"
path = "/hooks/forgejo"

[[repositories]]
name = "acme/demo"
```

```sh
export DEMIURGE_WEBHOOK_SECRET='replace-with-the-Forgejo-webhook-secret'
cargo run -- daemon --config .config/demiurge/config.toml
```

The daemon does not construct application DTOs or own Git-host fetching, VCS operations, persistence, or structured finding management. See the [active interaction](../application/interaction.md) and [canonical architecture](../architecture.md).
