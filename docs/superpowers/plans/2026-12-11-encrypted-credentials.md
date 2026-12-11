# Encrypted Credential Storage Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use
> superpowers:subagent-driven-development or superpowers:executing-plans.
> Steps use checkbox syntax for tracking.

**Goal:** Add encrypted SQLite credential storage.

**Architecture:** The container crate owns the encrypted store. The Git-host crate
will consume its credential-provider port in a separate plan.

**Tech Stack:** Rust 2024, `rusqlite` 0.44 with bundled SQLite, `sha2` 0.11,
`base64` 0.22, and `fernet` 0.2.2 with `rustcrypto`.

## Constraints

- Store `ciphertext BLOB`, never plaintext tokens.
- Use external `DEMIURGE_ENCRYPTION_KEY`; never persist it.
- Fail closed on missing, wrong, or corrupt keys/ciphertext.
- Use temporary databases and generated keys in tests.

### Task 1: Implement the encrypted store

**Files:**
- Create: `crates/demiurge-infrastructure-container/src/errors.rs`
- Create: `crates/demiurge-infrastructure-container/src/sqlite_cipher.rs`
- Create: `crates/demiurge-infrastructure-container/src/credentials.rs`
- Modify: `crates/demiurge-infrastructure-container/src/lib.rs`

**Private interfaces:**

```rust
SqliteCipher::new(key: &str) -> Result<Self, CredentialError>
SqliteCipher::encrypt(&self, plaintext: &str) -> Vec<u8>
SqliteCipher::decrypt(&self, ciphertext: &[u8])
    -> Result<String, CredentialError>
EncryptedCredentialStore::open(path, key) -> Result<Self, CredentialError>
EncryptedCredentialStore::get(&self, provider: &str, repository: Option<&str>)
    -> Result<Option<String>, CredentialError>
```

- [ ] Add `#[cfg(test)]` module tests inside the implementation modules using
  `tempfile::TempDir` for precedence, missing key, wrong key, corrupt ciphertext,
  and absent rows. Assert errors contain no key or token values.
- [ ] Run `cargo test -p demiurge-infrastructure-container`; expect compilation
  failure because the cipher and store APIs are absent.
- [ ] Hash UTF-8 key bytes with SHA-256, URL-safe-base64 encode the digest with
  padding, and construct `fernet::Fernet`. Map failures to `CredentialError`.
- [ ] Create this table and query exact scope before global scope:

```sql
CREATE TABLE IF NOT EXISTS git_host_credentials (
    provider TEXT NOT NULL,
    repository TEXT,
    ciphertext BLOB NOT NULL,
    PRIMARY KEY (provider, repository)
)
```

- [ ] Rerun the package tests; expect all credential tests to pass.
- [ ] Commit with `feat: add encrypted credential storage`.

## Self-review

Private APIs are tested in their defining modules, so the container crate can keep
its public surface limited to `Container`.
