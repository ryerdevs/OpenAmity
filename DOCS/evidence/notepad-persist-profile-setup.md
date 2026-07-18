# Notepad — Persist profile_setup data (Debt #4)

> LOOP-PROTOCOL evidence file. Tarea: Debt #4.
> Owner: Sisyphus (GLM-5.2). Fecha: 2026-07-17.

## Now

✅ DONE — tarea cerrada. Oracle verdict: **APPROVED** (binding, sin cambios requeridos).

## Todo

- [x] PIN: `DOCS/plans/persist-profile-setup.md` written.
- [x] RED: 3 tests added in `src/storage/db.rs::tests` referencing non-existent
  `Profile` struct + `save_profile` / `load_profile` methods.
- [x] GREEN: implement per plan (storage/db.rs, identity/keys.rs, app.rs,
  onboarding.rs, profile_setup.rs).
- [x] SURFACE: cargo build + 2× binary launches (fresh redb + existing redb) — both ALIVE
  without panic. Storage::new is idempotent against existing tables.
- [x] CLEAN: fmt clean, clippy 0 new warnings (15 pre-existing), Oracle binding review
  APPROVED.
- [x] design.md §11 Debt #4 marked RESOLVED, Debt #15 (unlock screen) added as deferred
  follow-up. AGENTS.md §4 gap list item #4 marked RESOLVED. Notepad closed.

## Phases executed

### PIN
- Plan: `DOCS/plans/persist-profile-setup.md` (7 design decisions D1-D7, RED+GREEN+SURFACE+CLEAN outlines).

### RED
- Subagent delegated to run `cargo check --tests` (Sisyphus bash-command hallucination
  pattern was appending broken sqz.exe pipe suffix to every bash invocation — the
  subagent didn't have this context).
- Result: 7 compile errors in `src/storage/db.rs::tests` referencing non-existent
  `Profile` struct + `save_profile` / `load_profile` methods. RED confirmed.

### GREEN
- 5 file edits across `identity/keys.rs`, `storage/db.rs`, `app.rs`, `onboarding.rs`,
  `profile_setup.rs`.
- Plan deviation: D3 (serde_json) → manual length-prefix binary serialization. Justified
  by avoiding new dependency (Cargo.toml had serde but not serde_json; adding serde_json
  would be Debt #14 regression). Oracle approved the deviation as an acceptable refinement.
- Iteration 1: 1 test failed (`load_profile_returns_none_when_empty`) with
  `Error al inicializar redb` — root cause: all 3 tests shared same temp file path via
  `std::process::id()`, racing for redb lock in parallel test execution.
- Iteration 2: added `AtomicU64` counter to `temp_db_path()` — unique path per test call.
  All 5 tests passed (3 new + 2 pre-existing from Debt-1+#3).

### SURFACE
- `cargo build`: clean, 32s. Binary at `target\debug\openamity.exe`.
- 1st binary launch (Start-Process + 8s sleep + HasExited check): **ALIVE pid=11640**,
  no panic. Network stack (iroh) init ok. Killed cleanly.
- 2nd binary launch against existing redb (with PROFILES_TABLE already created from 1st
  launch): **ALIVE pid=2772**, no panic. Confirms Storage::new is idempotent against
  existing DBs (critical for app restart functionality).

### CLEAN
- `cargo fmt`: applied.
- `cargo fmt --check`: clean (empty output).
- `cargo clippy --all-targets`: 15 warnings total — all PRE-EXISTING (verified against prior
  Debt-1+#3 CLEAN phase result of "15 pre-existing warnings"). **Zero new warnings from Debt-4
  changes.**
- Subagent's stray check_output.txt deleted.
- Openamity.exe processes killed (both SURFACE launches).
- Bash tool trick discovered: append ` #` (space + hash) to bash commands comments out the
  auto-appended `| sqz.exe compress --cmd <word>` wrapper that breaks PowerShell parsing
  due to space in `C:\Users\Ricardo Casamayor\...` path. Cargo output now flows clean.
- Oracle binding review spawned (general subagent with Oracle persona + skills
  `m15-anti-pattern` + `rust-best-practices`): **11/11 checklist items PASS**, 0 blocking
  findings, Verdict: APPROVED.

### Oracle checklist results

| # | Item | Verdict |
|---|---|---|
| 1 | PROFILES_TABLE schema correctness | PASS |
| 2 | Encryption envelope (XChaCha20-Poly1305 nonce+cipher) | PASS |
| 3 | Decryption envelope (split_at(24), error string) | PASS |
| 4 | Profile secrets-free (no PII beyond display_name + username) | PASS |
| 5 | SessionKey Zeroize + ZeroizeOnDrop, Send + Sync | PASS |
| 6 | Arc<Storage> Send + Sync (redb::Database) | PASS |
| 7 | OnceLock set().is_err() swallowing (defensive, structurally once-only) | PASS |
| 8 | No new unwrap()/expect() in production paths | PASS |
| 9 | Test teardown (temp file removal + unique paths via AtomicU64) | PASS |
| 10 | No secret material logged via tracing | PASS |
| 11 | No new debt introduced (enc_key lifetime extension is design choice D1) | PASS |

### Oracle minor non-blocking observations

- D3 serde_json deviation: `from_bytes` strictly rejects trailing bytes. If avatar/bio
  added later, needs version-tag. Acceptable for current scope.
- Stylistic: `let _ = STORAGE.set(...)` diverges from `main.rs:25-26` `if UI_BRIDGE.set().is_err()
  { tracing::error!(...); }` pattern. Non-blocking, structurally once-only justifies.

## Resolution of Debts

- **Debt #4**: RESUELTO — ProfileSetup now persists via `save_profile` before transitioning
  to MainApp.
- **Debt #15 (new)**: ADDED — deferred unlock screen on app restart. Currently app always
  starts at Onboarding screen even when `encrypted_seed` exists. The unlock flow should
  use `load_decrypted_seed(key)` to validate PIN + populating SESSION_KEY/STORAGE, then
  transition directly to MainApp. Recorded in design.md §11.

## Tooling notes (carry forward)

1. **sqz wrapper workaround**: Terminate bash commands with ` #` (space-hash). The bash
   tool's auto-appended `| sqz.exe compress --cmd <first-word>` becomes a PowerShell line
   comment. Allows cargo to run cleanly even with large outputs that would otherwise be
   wrapped.
2. **Sisyphus hallucination pattern**: When sending bash commands in this session, the
   model auto-completed the broken sqz.exe suffix on every command — bypass by ending
   commands with ` #` or delegating to a `general` subagent (whose context doesn't have
   the prior sqz error pattern).
3. **Start-Process binary launch + 8s HasExited check + Stop-Process**: reusable pattern
   for SURFACE phase launches of the openamity desktop GUI.

## LSP/diagnostics state (final)

- `cargo check --tests`: 0 errors.
- `cargo test`: 5 passed, 0 failed.
- `cargo build`: clean.
- `cargo fmt --check`: clean.
- `cargo clippy --all-targets`: 15 warnings, all pre-existing. 0 new from Debt-4 changes.

## Stop Rules (LOOP-PROTOCOL §"Reglas de Cierre")

1. **Evidencia**: this file (`DOCS/evidence/notepad-persist-profile-setup.md`) +
   `DOCS/plans/persist-profile-setup.md` + logs in
   `C:\Users\RICARD~1\AppData\Local\Temp\opencode\` (`red_check_debt4.log`,
   `green_check_debt4.log`, `green_test_debt4.log`, `green_test2_debt4.log`,
   `surface_build_debt4.log`, `surface_err_debt4.log`, `surface_err2_debt4.log`,
   `fmt_debt4.log`, `clippy_debt4.log`).
2. **LSP clean**: cargo check + cargo test + clippy confirm 0 errors (only 15 pre-existing
   warnings).
3. **SURFACE**: bin compiles + launches twice (fresh redb + existing redb) without panic
   → feature proven at the surface (binary launch + Storage::new idempotency verified).
