# demiurge — Pull Request Review Tool

> [!NOTE]
> If you are viewing this repository elsewhere, it may be a read-only mirror. The original repository lives on Codeberg: [https://codeberg.org/gbrennon/demiurge](https://codeberg.org/gbrennon/demiurge).

Demiurge is a Rust workspace for reviewing pull requests with an OpenAI-compatible large-language-model provider. The current program accepts repository, pull-request number, title, and diff directly, makes one synchronous LLM request, and returns the provider's plain-text response.

## Current modes

- `review` runs one review from command-line arguments and prints the text response.
- `daemon` reads tab-separated review requests from standard input and writes one response per line.
- `tui` is a compatibility terminal mode initialized from environment variables and submits the same one-shot request.

The Forgejo Git-host and local VCS adapters are implemented and constructible, but they are not connected to the current review path. The additional JSON DTO/port pairs are declared and tested contracts, not implemented review orchestration. Structured findings, persistence, and multi-agent orchestration remain open boundaries.

Read the [documentation index](docs/README.md), [canonical architecture](docs/architecture.md), [application interaction](docs/application/interaction.md), and [development guide](docs/development.md) for the implementation details.

## Usage

Install Rust through [rustup](https://rustup.rs/) and run from the workspace root:

```text
cargo run -- review --help
```

The `review` mode accepts these exact flags:

```text
--repository REPOSITORY
--pull-request PULL_REQUEST
--title TITLE
--diff DIFF
```

The daemon accepts the same four values as tab-separated input lines. The compatibility TUI reads `DEMIURGE_REPOSITORY`, `DEMIURGE_PULL_REQUEST`, `DEMIURGE_TITLE`, and `DEMIURGE_DIFF`.

## Configuration

Normal execution reads `.config/demiurge/config.toml` unless `--config PATH` selects another settings file. The file contains `[llm]` (`endpoint` and `model`) and `[git_host]` (`endpoint`) sections. Encrypted Git-host credentials require the external `DEMIURGE_ENCRYPTION_KEY` environment variable. Credential values and keys are never committed.

`review --help` is handled before settings loading, so help does not require a configuration file, encryption key, or running LLM server.

## License

Demiurge is licensed under either of the following, at your option:

- [MIT License](LICENSE-MIT)
- [Apache License, Version 2.0](LICENSE-APACHE)

## Testing

Use the canonical fast local command:

```text
just test-local
```

Other local checks are documented in [docs/development.md](docs/development.md). The live llama.cpp integration test is gated by `DEMIURGE_LLAMA_CPP_E2E=1`. `DEMIURGE_LLAMA_CPP_ENDPOINT` is optional and overrides the test's default endpoint when an alternate server is intentionally available.
