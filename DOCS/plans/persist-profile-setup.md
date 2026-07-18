# PIN — Persist profile_setup data (Debt #4)

> LOOP-PROTOCOL plan. Owner: Sisyphus (GLM-5.2). Fecha: 2026-07-17.
> Authoritative source: `design.md` §3.4, §9 Phase 1, §11 Debt #4.

## Goal

`ui/screens/profile_setup.rs` (91 LOC) collects `display_name` + `username`, then on
button click transitions to `MainApp` without persisting anything. No `profiles` table
exists in redb. **Resolve Debt #4**: persist profile under XChaCha20-Poly1305 envelope
into a new `PROFILES_TABLE` before transitioning.

## Scope

### In scope
- Add `Profile` struct + `PROFILES_TABLE` in `storage/db.rs`.
- Add `Storage::save_profile(enc_key, &Profile)` + `Storage::load_profile(enc_key) -> Result<Option<Profile>>`.
- Add `SessionKey` (`Zeroize` + `ZeroizeOnDrop` wrapper around `[u8;32]`) in `identity/keys.rs`.
- Add `STORAGE: OnceLock<Arc<Storage>>` + `SESSION_KEY: OnceLock<SessionKey>` in `app.rs`.
- Wire `Onboarding::finish_onboarding` to populate the OnceLocks after seed save.
- Wire `ProfileSetup` "Finalizar Configuración" handler to call `save_profile` then transition.
- 2+ unit tests (RED → GREEN).
- SURFACE: launch binary + manual walk through onboarding → profile → main_app.
- CLEAN: cargo fmt + clippy + Oracle binding review (storage/db.rs touched).

### Out of scope (defer)
- Unlock screen on app restart (no password prompt at startup → still lands at Onboarding).
  This is a separate Debt item — track in `design.md` §11 as new Debt #15.
- Static salt fix (Debt #6) — separate crypto debt, requires Oracle review.
- Profile editing UI from UserSettings modal — Phase 2.
- Avatar/bio fields — only display_name + username persist today.
- Moving `derive_encryption_key` to return `SessionKey` instead of `[u8;32]` — touches
  `identity/keys.rs` (Oracle binding territory), and the existing `save_encrypted_seed` API
  takes `&[u8;32]` anyway. Leave as-is; the key is wrapped at the storage layer boundary.

## Design decisions

### D1. Encryption key lifetime extension via `SessionKey` OnceLock

**Decision**: Introduce `pub static SESSION_KEY: OnceLock<SessionKey>` in `app.rs`.
Onboarding populates it after deriving the Argon2id key. ProfileSetup reads it.

**Justification**: Currently `derive_encryption_key(&password)` returns a bare `[u8;32]` that
is dropped at the end of `finish_onboarding`. Debt #4 needs that key again to encrypt the
profile. Re-prompting the user for password right after onboarding is a UX regression.
Extending the key's lifetime to the session is **by design** — Phase 2 needs the same key
for any redb read/write (channel state, presence, etc.).

**Secret hygiene**: Wrap as `SessionKey { bytes: [u8;32] }` deriving `Zeroize + ZeroizeOnDrop`,
mirroring the existing `SecureRootKey` pattern (`identity/keys.rs:8-11`). OnceLock<T: Send>
drops T on program exit → zeroization happens even on abrupt exit.

**Threat model note**: This extends the enc_key's in-memory lifetime from "seconds during
onboarding" to "entire session". Acceptable per `THREAT_MODEL.md` — the adversary with
runtime memory access already wins (out-of-scope); we defend against cold-disk + weak-PIN
(Debt #6 territory), not against RAM scraping.

### D2. Storage handle threading via `STORAGE: OnceLock<Arc<Storage>>`

**Decision**: Add `pub static STORAGE: OnceLock<Arc<Storage>>` in `app.rs`. Onboarding opens
`Storage::new("openamity.redb")` (existing code) and stores `Arc::new(db)` into the OnceLock.
ProfileSetup reads `STORAGE.get()` and calls `save_profile` / `load_profile` via `Arc::clone`.

**Justification**: `Storage` methods all take `&self` (not `&mut self`), so `Arc<Storage>` is
safe to share. OnceLock avoids global mutable state. Matches the established `UI_BRIDGE`
pattern — consistency with existing debt-resolution architecture.

### D3. Serialization: serde_json

**Decision**: `Profile` derives `serde::Serialize, serde::Deserialize`; storage layer
calls `serde_json::to_vec(&profile)` → encrypt → store, and reverse on load.

**Justification**: `serde = { version = "1.0", features = ["derive"] }` is already in
`Cargo.toml:51`. No new dep. Avoids inventing a binary format with length-prefix encoding
(the alternative considered). Forward-compatible: adding avatar/bio fields later won't
break older stored Profiles (serde tolerates missing optional fields).

### D4. PROFILES_TABLE schema

**Decision**: `const PROFILES_TABLE: TableDefinition<&str, &[u8]> = TableDefinition::new("profiles");`
Single-row pattern: key `"self"`, value = `nonce(24) || ciphertext` (matches the existing
encrypted_seed storage format byte-for-byte).

**Justification**: OpenAmity is single-user per install (see design.md §1 Identity). No
multi-user profile concept exists today. Single-row table is the minimum viable schema;
migrating to per-user rows is a future concern if/when multi-account is added.

### D5. Onboarding must populate OnceLocks

**Decision**: In `onboarding.rs::finish_onboarding` (lines 30-55), after
`db.save_encrypted_seed(&enc_key, &seed())` succeeds, before
`state.set(AppState::ProfileSetup)`:
1. Wrap `enc_key` in `SessionKey::new(enc_key)`.
2. `let _ = SESSION_KEY.set(session_key);` — ignore AlreadyInitialized error (defensive).
3. `let _ = STORAGE.set(Arc::new(db));` — same.
4. Transition to ProfileSetup as before.

**Justification**: Minimum-diff change to onboarding. No props, no context — OnceLock mirrors
the UI_BRIDGE precedent.

### D6. ProfileSetup handler change

**Decision**: Replace the current `state.set(AppState::MainApp)` line in the "Finalizar Configuración"
onclick handler (profile_setup.rs:82) with:
```rust
onclick: move |_| {
    error_msg.set(None);
    let Some(storage_arc) = STORAGE.get() else {
        error_msg.set(Some("Sesión no inicializada. Reinicia la app.".into()));
        return;
    };
    let Some(session_key) = SESSION_KEY.get() else {
        error_msg.set(Some("Sesión no inicializada. Reinicia la app.".into()));
        return;
    };
    let profile = Profile {
        display_name: display_name().trim().to_string(),
        username: username().trim().to_string(),
    };
    match storage_arc.save_profile(session_key.expose(), &profile) {
        Ok(()) => state.set(AppState::MainApp),
        Err(e) => error_msg.set(Some(e.into())),
    }
}
```

Add a local `error_msg` Signal to ProfileSetup (currently has none). Render an `alert-error`
div when `Some`.

**Justification**: Mirrors onboarding's error-display pattern. Defensive checks on OnceLocks
the user never sees unless something is wrong.

### D7. Idempotency of save_profile

**Decision**: `save_profile` overwrites any existing "self" row (redb `insert` semantics
already do this — the existing `save_encrypted_seed` relies on it for the "encrypted_seed"
key). Document the overwrite behavior in the doc comment.

## Implementation outline

### `src/identity/keys.rs`
Add:
```rust
#[derive(Zeroize, ZeroizeOnDrop)]
pub struct SessionKey {
    bytes: [u8; 32],
}

impl SessionKey {
    pub fn new(bytes: [u8; 32]) -> Self {
        Self { bytes }
    }
    pub fn expose(&self) -> &[u8; 32] {
        &self.bytes
    }
}
```
No other changes to keys.rs. Keep `derive_encryption_key` returning bare `[u8;32]` — backward
compat with existing `save_encrypted_seed(&[u8;32], &str)` API.

### `src/storage/db.rs`
Add:
```rust
use serde::{Serialize, Deserialize};

const PROFILES_TABLE: TableDefinition<&str, &[u8]> = TableDefinition::new("profiles");

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
pub struct Profile {
    pub display_name: String,
    pub username: String,
}
```
In `Storage::new`: open both IDENTITY_TABLE and PROFILES_TABLE in the same init txn.
Add:
```rust
impl Storage {
    pub fn save_profile(&self, enc_key: &[u8; 32], profile: &Profile) -> Result<(), &'static str>;
    pub fn load_profile(&self, enc_key: &[u8; 32]) -> Result<Option<Profile>, &'static str>;
}
```
Both methods follow the encrypted_seed pattern: 24-byte random nonce, XChaCha20-Poly1305,
`nonce || ciphertext` storage. `load_profile` returns:
- `Ok(None)` if key "self" absent.
- `Ok(Some(Profile))` if decrypt + deserialize succeeds.
- `Err("...")` for crypto or deserialization failure (likely wrong key / corrupted data).

### `src/app.rs`
Add:
```rust
use crate::storage::db::Storage;
use crate::identity::keys::SessionKey;
use std::sync::Arc;

pub static STORAGE: OnceLock<Arc<Storage>> = OnceLock::new();
pub static SESSION_KEY: OnceLock<SessionKey> = OnceLock::new();
```
Add 1 test for Profile roundtrip (deferred to storage/db.rs — better housing).

### `src/ui/screens/onboarding.rs`
In `finish_onboarding`, after `db.save_encrypted_seed(&enc_key, &seed())` succeeds:
```rust
let _ = SESSION_KEY.set(SessionKey::new(enc_key));
let _ = STORAGE.set(Arc::new(db));
state.set(AppState::ProfileSetup);
```
Move `enc_key` ownership — currently `enc_key` is consumed by `save_encrypted_seed` as
`&[u8;32]` ref, so enc_key is still owned by the closure, no clone needed.

### `src/ui/screens/profile_setup.rs`
- Add `error_msg: Signal<Option<String>>`.
- Replace the `onclick` body with the D6 logic.
- Add an `alert-error` div when `error_msg` is Some.
- Existing imports get `use crate::app::{STORAGE, SESSION_KEY};` and
  `use crate::storage::db::Profile;`.

## RED phase (failing tests first)

Add tests in `storage/db.rs`:
```rust
#[cfg(test)]
mod tests {
    use super::*;

    fn temp_db_path() -> std::path::PathBuf {
        let mut p = std::env::temp_dir();
        p.push(format!("openamity_test_{}.redb", std::process::id()));
        let _ = std::fs::remove_file(&p);
        p
    }

    // given a freshly opened Storage and a Profile,
    // when save_profile then load_profile,
    // then the loaded Profile equals the original.
    #[test]
    fn profile_round_trip_via_save_load() { ... }

    // given an empty Storage,
    // when load_profile is called before any save,
    // then Ok(None) is returned.
    #[test]
    fn load_profile_returns_none_when_empty() { ... }

    // given wrong enc_key vs the one used to save,
    // when load_profile is called,
    // then Err is returned (decrypt fails).
    #[test]
    fn load_profile_fails_with_wrong_key() { ... }
}
```

Also add 1 test in `app.rs` referencing `Profile` fields to ensure import wiring:
```rust
// given Profile constructed with display_name + username,
// when fields are read,
// then they match what was set.
#[test]
fn profile_construct_and_read() { ... }
```

Strategy: write all 4 tests first → `cargo check --tests` produces E0425/E0599 on
`Profile`, `save_profile`, `load_profile`, `STORAGE`, `SESSION_KEY` → confirmed RED.

## GREEN phase

Implement per "Implementation outline" above. Iterate until:
- `cargo check --tests` clean.
- `cargo test` passes all tests (existing 2 + new 4 = 6 total).

## SURFACE phase

1. `cargo build` — binary compiles.
2. Delete `openamity.redb` (test must run against fresh DB).
3. `Start-Process` openamity.exe.
4. Manual QA (deferred to user — agent cannot interact with GUI): walk onboarding with a
   test mnemonic, fill Profile form, click "Finalizar Configuración", confirm MainApp shown,
   reopen app + (out-of-scope: unlock screen deferred) — for now, re-run and confirm the
   redb file has the `profiles` table populated by inspecting with a Python redb reader
   (or `cargo run --example dump_profiles` — out-of-scope, defer).
5. **Agent-level SURFACE**: launch binary, sleep 8s, confirm no panic (same pattern as
   Debt #1 task). Re-run a 2nd time to ensure idempotent Storage::new (existing redb not
   corrupted by 1st run's table additions).
6. Kill + clean.

## CLEAN phase

1. `cargo fmt --all`.
2. `cargo fmt --check` clean.
3. `cargo clippy --all-targets` — 0 new warnings (pre-existing 15 untouched).
4. `cargo test` — all pass.
5. Process cleanup (kill any openamity.exe remnants).
6. **Oracle binding review** — required per AGENTS.md §6 "Never edit `storage/db.rs` without
   Oracle review". Spawn general subagent with Oracle persona + skills:
   - `m15-anti-pattern` (Rust idioms).
   - `rust-best-practices`.
   Checklist:
   a. PROFILES_TABLE schema correctness.
   b. Encryption envelope byte-for-byte matches encrypted_seed pattern (nonce length, cipher).
   c. `Profile` struct secrets-free (no accidental PII beyond display_name + username).
   d. `SessionKey` `Zeroize + ZeroizeOnDrop` derive macro correctness.
   e. `Aes`/`Arc` — no `Send`/`Sync` violations.
   f. OnceLock error handling — `set().is_err()` swallowed gracefully.
   g. No `unwrap()` / `expect()` introduced in production paths (Debt #13).
   h. Test teardown — temp_db_path file removal after test.
   i. No secret material logged via tracing.
   j. No new debt introduced.

## Verification Gates (per AGENTS.md §8)

```bash
cargo build                                  # compiles
cargo check --tests                          # tests compile
cargo test                                   # all pass
cargo clippy --all-targets                   # 0 new warnings
cargo fmt --check                            # clean
```

## Risk assessment

- **Low risk**: redb schema migration — `Storage::new` opens additional table on existing
  redb file; redb handles "table already exists" via `open_table`. Tested by SURFACE re-run.
- **Low risk**: enc_key lifetime extension — already justified in D1.
- **Medium risk**: serde round-trip with non-UTF8 input — display_name accepts any UTF-8 from
  Dioxus input event; serde_json handles Unicode correctly. Test covers ASCII + Unicode.
- **No crypto risk**: envelope encryption pattern is byte-for-byte copied from existing
  `save_encrypted_seed` which Oracle reviewed during the original Debt #1+#3 implementation.
