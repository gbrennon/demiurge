# Review Fix Report

This report records the three review fixes, optional authorization coverage,
and verification evidence.

## Credential global scopes

`EncryptedCredentialStore::find_global` now treats both `repository IS NULL` and
`repository = ''` as provider-global credentials. The regression test
`returns_empty_repository_credential_as_global_credential` reproduces the empty
scope and verifies fallback for another repository.

A focused end-to-end test,
`sends_stored_credential_as_forgejo_authorization_header`, seeds the encrypted
credential store, fetches a pull request through `ForgejoGitHost`, and asserts
the server receives `Authorization: token credential-token`.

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

TDD red tests were observed before implementation: the empty-scope credential
test failed (0 passed, 1 failed), and the two mode-help tests failed (0 passed,
2 failed). After implementation, focused tests passed:

- `cargo test -p demiurge-infrastructure-container --lib`: 15 passed.
- `cargo test -p demiurge-presentation-composition --test integration`: 17
  passed.
- `cargo test -p demiurge-infrastructure-git-host --test integration`: 4
  passed.
- `just ci`: exit 0; all test targets passed.
- `just semgrep`: exit 0; 0 findings across 76 targets.
