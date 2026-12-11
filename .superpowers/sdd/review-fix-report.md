# Review Fix Report

This report records the three review fixes, optional authorization coverage,
and verification evidence.

## Credential global scopes

`EncryptedCredentialStore` now uses `repository IS NULL` as the canonical
provider-global representation. Opening a store migrates legacy
`repository = ''` rows to `NULL`; when both encodings exist for a provider, the
canonical `NULL` row is retained and the legacy duplicate is removed before
lookup. The global unique index covers both encodings during persistence, so a
mixed global pair cannot be inserted after migration.

`normalizes_mixed_global_encodings_before_lookup` seeds both legacy encodings,
verifies deterministic selection of the canonical token, asserts one remaining
`NULL` row, and proves a second empty-scope global insert is rejected. The
existing `returns_empty_repository_credential_as_global_credential` regression
proves an empty-scope credential remains readable through migration.

A focused end-to-end test,
`sends_stored_credential_as_forgejo_authorization_header`, seeds the encrypted
credential store, fetches a pull request through `ForgejoGitHost`, and asserts
the server receives `Authorization: token credential-token`.

## Legacy NULL-global duplicates

Migration now deduplicates legacy provider-global rows with
`repository IS NULL` before converting empty-scope rows and creating the
unique index. It retains the lowest `rowid` for each provider, so the
canonical row and token are deterministic while repository-scoped rows remain
untouched.

`normalizes_duplicate_null_global_credentials_before_index_creation` seeds two
legacy NULL-global rows, verifies the first row remains readable after opening
the store, and asserts one NULL-global row remains. The TDD red run failed with
`UNIQUE constraint failed: git_host_credentials.provider`; the green run passed
after the migration fix.

## Forgejo credential documentation

The Forgejo module, adapter, and constructor docs now describe injected
credential-provider resolution at request time, encrypted XDG SQLite storage,
the external `DEMIURGE_ENCRYPTION_KEY`, and the absence of plaintext secret
configuration or persistence on the adapter. TUI clarification is unchanged.

## Mode-specific help

The help shortcut now applies only when the selected mode is `review` (or the
existing top-level help token), so daemon and TUI help tokens are not passed to
the review-only clap parser. Regression tests cover both `daemon --help` and
`tui --help`; they reach normal container setup and do not produce the previous
unknown-subcommand error. Existing review-help tests remain green.

## LLM endpoint documentation

The opt-in llama.cpp integration instructions now use the canonical
`DEMIURGE_LLAMA_CPP_ENDPOINT` variable, matching
`tests/integration/llama_cpp_review.rs` and its default endpoint.

## Verification

TDD red tests were observed before implementation:
`normalizes_mixed_global_encodings_before_lookup` exited 101 because both
global rows remained (`left: 2`, `right: 1`), and
`normalizes_duplicate_null_global_credentials_before_index_creation` exited
101 with `UNIQUE constraint failed: git_host_credentials.provider`. After
implementation, focused tests passed:

- `cargo test -p demiurge-infrastructure-container --lib`: 17 passed, 0
  failed.
- `cargo test -p demiurge-presentation-composition --test integration`: 17
  passed.
- `cargo test -p demiurge-infrastructure-git-host --test integration`: 4
  passed.
- `just ci`: exit 0; format, coverage, and workflow checks completed.
- `just semgrep`: exit 0; 0 findings across 76 files with 23 rules.

## Durable Git-host documentation

Updated `docs/crates/demiurge-infrastructure-git-host.md` to describe
injected credential-provider construction, encrypted SQLite storage in the XDG
configuration directory, external `DEMIURGE_ENCRYPTION_KEY`, and request-time
credential resolution. No secret values or TUI token settings were added.
`git diff --check` passed; both changed relative Markdown links resolve; and
the stale optional-token and secret-like scan found no matches.

Verification:

- `just ci`: exit 0; format, tests, coverage (90.5%, threshold passed), lint,
  build, and workflow checks completed.
- `just semgrep`: exit 0; 0 findings across 76 targets and 23 rules.

## Construction-boundary wording correction

Updated `docs/crates/demiurge-infrastructure-git-host.md` to say the
container can provide the Forgejo adapter on demand with an injected
credential provider. The encrypted XDG SQLite storage,
`DEMIURGE_ENCRYPTION_KEY`, request-time credential resolution, and
unconnected review-flow statements remain explicit.

Exact gate results at the new HEAD:

- `just ci`: exit 0; format, tests, coverage (90.5%, threshold passed), lint,
  build, and workflow checks completed.
- `just semgrep`: exit 0; 0 findings, 23 rules, 76 targets scanned.
