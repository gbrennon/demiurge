# Forgejo Credential Resolution Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use
> superpowers:subagent-driven-development or superpowers:executing-plans.
> Steps use checkbox syntax for tracking.

**Goal:** Resolve Forgejo credentials at request time by repository.

**Architecture:** The Git-host crate owns the credential-provider port. The
container's encrypted store will implement it without a dependency cycle.

## Implementation

### Task 1: Add the provider boundary

**Files:**
- Modify: `crates/demiurge-infrastructure-git-host/src/forgejo_git_host.rs`
- Modify: `crates/demiurge-infrastructure-git-host/src/lib.rs`
- Modify: `crates/demiurge-infrastructure-git-host/tests/integration/forgejo_git_host.rs`
- Modify: `crates/demiurge-infrastructure-container/src/credentials.rs`

**Interfaces:**

```rust
pub trait GitHostCredentialProvider {
    fn token_for(&self, repository: &str)
        -> Result<Option<String>, GitHostError>;
}

ForgejoGitHost::new(
    endpoint: impl Into<String>,
    credentials: Box<dyn GitHostCredentialProvider>,
) -> Self
```

- [ ] Write a fake-provider test that records `owner/repository`, returns a token,
  and proves the HTTP request receives the Authorization header.
- [ ] Add a provider-error test that proves no HTTP request is made.
- [ ] Run `cargo test -p demiurge-infrastructure-git-host --test integration`;
  expect compilation failure because the trait and constructor are absent.
- [ ] Replace the adapter's `Option<String>` field with a boxed resolver.
- [ ] Resolve the token immediately before the HTTP call. Preserve unauthenticated
  requests when the resolver returns `None`.
- [ ] Implement the trait for the container store adapter by calling its provider
  and repository lookup.
- [ ] Rerun the focused test command; expect all tests to pass.
- [ ] Commit with `feat: resolve Git-host credentials per repository`.

## Self-review

The port is owned by the adapter crate, the implementation remains in the
container crate, and no presentation crate sees credential types.
