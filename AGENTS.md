# OpenAmity — Agent Context

OpenAmity is a pure-Rust, serverless, P2P Discord-style communication platform.
**Desktop only** (Windows, Linux, macOS). No backend, no accounts — identity is a
BIP39 seed phrase. **Extreme privacy** is a non-negotiable invariant. Built on
Dioxus (GUI), iroh (P2P/CRDTs), redb (local DB), and XChaCha20-Poly1305 (crypto).

## Commands

```bash
cargo build                                 # compile
cargo clippy --all-targets -- -D warnings   # zero warnings required
cargo fmt --check                           # formatting clean
cargo test                                  # run all tests
```

> `[profile.dev]` sets `debug = 0` + `split-debuginfo = "unpacked"` for fast
> links on Windows. Cold `cargo test` takes ~11 min first run; subsequent runs
> are incremental.

## Project Map

```
src/
├── main.rs              Entry point: Tokio runtime in background thread,
│                        mpsc channels, Dioxus window + custom head (Tailwind 4/DaisyUI 5 CDN).
├── app.rs               Root component: AppState router (Onboarding → Login → ProfileSetup → MainApp),
│                        UiBridge + STORAGE + SESSION_KEY OnceLocks, drain coroutine, tests.
├── identity/            BIP39, Argon2id KDF, Ed25519 device keys. SecureRootKey + SessionKey
│                        both zeroize on drop. Never import from ui/.
├── storage/             redb wrapper + XChaCha20-Poly1305 envelope encryption. Seed and profile
│                        persistence. Never import crypto primitives directly from ui/.
├── network/             iroh P2P manager: in-memory node, iroh-docs namespaces, iroh-gossip,
│                        mpsc driver. NetworkManager owns the iroh Endpoint + Router.
└── ui/
    ├── screens/         onboarding.rs (6-step wizard), login.rs (PIN unlock), profile_setup.rs,
    │                    main_layout.rs (ServerRail + sidebar/chat routing).
    └── components/      server_rail, channel_list, chat_area, dm_sidebar, friends_area,
                         modals (CreateServer/UserSettings), context_menu.
```

**Planned modules** (do not create speculatively):
- `domain/` — pure business logic (roles, permissions). No external deps.
- `audio/` — cpal capture, opus encode, sonora AEC. 10-person MVP cap.

## Boundaries

### Always
- `Result<T, &'static str>` in leaf modules, `anyhow::Result<T>` across module boundaries.
- `Zeroize` + `ZeroizeOnDrop` on every struct that holds key material. No exceptions.
- `tracing::info!` / `warn!` / `error!` over `println!` / `dbg!`.
- Propagate errors with `?`. Never `match` a `Result` only to `.unwrap()`.
- Dioxus state via `use_context_provider` at the root — never prop drilling.
- DaisyUI 5 classes mandatory on all UI elements. Discord palette only
  (`#313338` chat bg, `#2B2D31` sidebar, `#1E1F22` rail).

### Ask First
- Edits to `identity/keys.rs` or `storage/db.rs` (crypto surface — review required).
- New dependencies: pin to concrete minor version (`"0.5"`), never `version = "*"`.
- Changes to the XChaCha20-Poly1305 envelope or Argon2id KDF parameters.

### Never
- Import `chacha20poly1305`, `argon2`, or `ed25519-dalek` directly from `ui/`.
- `unwrap()` / `expect()` in production paths. Tracked debt: `main.rs` (Tokio Runtime::new),
  `keys.rs` (mnemonic generation), `server_rail.rs` (array indexing), `modals.rs`.
- Commit `openamity.redb` or `iroh_data/` (both in `.gitignore`).
- Suppress type errors with `as any`, `@ts-ignore`, or equivalent.
- Delete failing tests to "pass" — fix the code or document the pre-existing failure.

## Code Style

```rust
// Secret material — always zeroize:
#[derive(Zeroize, ZeroizeOnDrop)]
pub struct SecureRootKey { bytes: [u8; 32] }

// Error propagation, never match-and-unwrap:
fn load_seed(db: &Database) -> Result<SecureRootKey, &'static str> { todo!() }
```
- Comments explain WHY, never WHAT. BDD markers (`// given`, `// when`, `// then`)
  welcome in tests. No AI-generated comments unless requested.
- Files > 250 pure LOC are an architectural defect — split by responsibility, never
  into `utils.rs`, `helpers.rs`, `common.rs`.

## Testing

- Tests live in-source (`#[cfg(test)] mod tests { ... }`). The project is a
  `bin` crate — integration tests under `tests/` require a `src/lib.rs` refactor
  (deferred).
- Run: `cargo test`. Cold compile: ~11 min. Incremental: seconds.
- When adding the first test to a file that has none, follow the pattern in
  `app.rs` (BDD comments, `use super::*`, test the public API).

## Gotchas

- **ed25519-dalek** is pinned via `*` (debt). The manual `OsRng` fill in `keys.rs`
  works around a `rand_core` feature flag mismatch — don't "fix" it without also
  pinning `ed25519-dalek` to a concrete version.
- **Static Argon2id salt** (`b"OpenAmityLocalSalt123"` in `keys.rs`) enables
  precomputation attacks against weak PINs. See `design.md` §Security for the
  fix plan (random 16-byte salt per install, stored next to `encrypted_seed`).
- **`iroh-blobs`, `cpal`, `opus`, `sonora`, `rubato`, `image`, `tray-icon`,
  `fluent`, `intl-memoizer`** are declared in `Cargo.toml` but unused. Do not
  add new code depending on them without wiring the feature first.
- **`iroh-gossip`** is a direct dependency (`"0.101"`). Used by `NetworkManager`.
- **13 crates** still use `version = "*"` in `Cargo.toml`. New deps must be
  pinned; existing ones tightened incrementally.

## References

| File | Purpose |
|---|---|
| [design.md](design.md) | Living architecture reference (authoritative — overrides this file on conflict) |
| [ARCHITECTURE.md](ARCHITECTURE.md) | v5.1 plan snapshot (stale — see design.md) |
| [THREAT_MODEL.md](THREAT_MODEL.md) | Adversary model, crypto commitments, explicit privacy limits |
| [SECURITY.md](SECURITY.md) | Vulnerability disclosure policy |
| [DOCS/LOOP-PROTOCOL.md](DOCS/LOOP-PROTOCOL.md) | PIN → RED → GREEN → SURFACE → CLEAN workflow |
| [.agents/skills/](.agents/skills/) | Installed agent skills (auto-loaded by description match) |
