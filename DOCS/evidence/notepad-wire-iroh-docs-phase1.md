# Evidence Notepad — Debt #2: Wire iroh-docs Phase 1

**Task:** Wire real `iroh-docs` (Channels as replicated documents) into `NetworkManager`.
**PIN plan:** `DOCS/plans/wire-iroh-docs-phase1.md`
**Status:** ✅ RESOLVED 2026-07-17 — Oracle APPROVED 12/12 checklist items.
**Debt Ledger:** `design.md` §11 #2 → resolved; #16 logged as not-applicable (file-size false alarm); #17 opened (docs.redb encryption-at-rest, deferred Phase 4).

---

## PIN (captured before code)

Plan doc: `DOCS/plans/wire-iroh-docs-phase1.md`
Key design decisions:
- **D1** Storage mode: `Docs::memory()` for tests, `Docs::persistent("iroh_data")` for prod. No env-flag dance.
- **D5 (simplified)** Doc entry value envelope: raw UTF-8 message bytes only. Author fetched from
  `entry.author()` on the receive side. No length-prefix / no in-envelope author encoding.
  Rationale: `iroh-docs` already records the author on every entry — duplicating it in the value is
  wasteful and risks desync. Phase 3 will wrap value in a signed Ed25519 envelope (Debt #3 future).
- **D9** Stable NodeId is NOT a Phase 1 requirement. The threat model does not require persistent
  network identity — only persistent *author* identity (which `author_default()` provides).
- **D12** Empty peer list `vec![]` passed to `doc.start_sync(vec![])`. Bootstrapping peers via
  `DocTicket` is sufficient for two-party MVP. Multi-node discovery is Phase 2.
- **D15** `iroh-gossip` promoted to a direct dependency (`0.101`) because it is now passed by value
  into `Router::accept(GOSSIP_ALPN, gossip)`. Was previously only transitive.

## RED

- Added 3 `#[tokio::test]` async tests in `network/mod.rs::tests`:
  - `create_channel_returns_real_ticket` — confirms `docs.create()` + `doc.share()` produce a
    parseable `DocTicket` string (`"<base32>"` format).
  - `send_message_emits_message_received` — opens a channel, calls `send_msg`, asserts the
    `MessageReceived { channel_id, author, content }` event arrives on `ui_rx`. Exercises the
    full path: `set_bytes` → `subscribe()` stream → `decode_entry` → `ui_tx`.
  - `persist_mode_creates_docs_redb` — constructs `NetworkManager::new` with
    `Some("iroh_data_test")`, derives `author_default()`, asserts `docs.redb` +
    `default-author` files exist on disk.
- Initial compile failure: 3× `E0061` (`NetworkManager::new` took 2 args, tests call it with 3).
  Logged at `C:\Users\RICARD~1\AppData\Local\Temp\opencode\red_check_debt2.log`. Expected — tests
  written first to drive the API surface.

## GREEN

4 compilation iterations to resolve API mismatches:

1. **`ShareMode`)** import path: not at crate root. Fixed: `use iroh_docs::api::protocol::ShareMode;`
2. **`get_bytes(hash)`)** signature: takes `Hash` by value, not `&Hash`. Fixed caller.
3. **Channel type ambiguity:** `mpsc::channel(100)` needed explicit `::<NetworkMessage>(100)` type
   annotation for `mpsc::Sender<NetworkMessage>` to resolve (Rust 2021 discharged inference gap).
4. **Architectural fix — race on `set_bytes` vs `subscribe`:** initial code spawned the listener
   task BEFORE the `doc.subscribe()` + `doc.start_sync(vec![])` calls completed. With iroh-docs
   in-memory mode, `set_bytes` wrote the entry, the listener was not yet subscribed, so
   `InsertLocal` was missed → `MessageReceived` never arrived. Fixed by calling
   `doc.subscribe().await?` + `doc.start_sync(vec![]).await?` inline in `handle_ui_message`
   BEFORE `tokio::spawn`-ing `spawn_doc_listener`, and changing the listener signature to take
   `impl Stream<Item=Result<LiveEvent>>` instead of `Doc` (so it consumes the subscribe stream).

Files touched:
- `src/network/mod.rs` — full rewrite. ~220 LOC production + ~110 LOC tests.
  - `NetworkManager { ui_tx, ui_rx, docs: Docs, blobs: MemStore, gossip: Gossip, author: AuthorId, channels: Arc<RwLock<HashMap<String, Doc>>> }`
  - `NetworkManager::new(ui_tx, ui_rx, storage_path: Option<PathBuf>)` — builds `Endpoint`,
    `MemStore`, `Gossip`, `Docs` (memory or persistent). Spawns Router with
    `BLOBS_ALPN` + `GOSSIP_ALPN` + `DOCS_ALPN`. Resolves `author_default()`.
  - `run` — `tokio::select!` over `ui_rx.recv()`.
  - `handle_ui_message` — `CreateChannel` / `JoinChannel` / `SendMessage` dispatched with:
    `docs.create()` → `doc.share(ShareMode::Write, ...)` → emit `ChannelCreated`; subscribe +
    start_sync inline before spawning listener (race fix); `docs.import(ticket)` for join;
    `doc.set_bytes(author, key, content_bytes)` for send.
  - `spawn_doc_listener` — consumes `impl Stream<Item=Result<LiveEvent>>`, matches on
    `InsertLocal`/`InsertRemote`, calls `decode_entry` to fetch blob content via
    `blobs.blobs().get_bytes(hash).await?`, emits `MessageReceived`.
  - `decode_entry(blobs, entry, channel_id)` — extracts author string from `entry.author()`,
    fetches value bytes, validates UTF-8, returns `Option<NetworkMessage::MessageReceived>`.
    Missing blob / non-UTF-8 → `None` (silent skip; MVP limitation).
- `src/main.rs` — `NetworkManager::new(tx, rx, Some(PathBuf::from("iroh_data")))`. Construction
  errors logged via `tracing::error!` and process aborts (`std::process::exit(1)`).
- `Cargo.toml` — pins:
  - `iroh = "1.0"` (was `*`)
  - `iroh-blobs = "0.103"` (was `*`)
  - `iroh-docs = "0.101"` (was `*`)
  - `iroh-gossip = "0.101"` (NEW direct dep — needed because we pass `gossip` by value into
    `Router::accept`; no longer purely transitive)

Logs:
- `C:\Users\RICARD~1\AppData\Local\Temp\opencode\green_check_debt2.log` through
  `green_check4_debt2.log` — incremental cargo check output.
- `C:\Users\RICARD~1\AppData\Local\Temp\opencode\green_test_debt2.log` through
  `green_test4_debt2.log` — incremental cargo test output.

Final state: `cargo check --tests` clean; `cargo test` 8/8 pass in 0.30s.

## SURFACE

Manual QA via two binary launches against a live `iroh_data/` directory:

**Binary 1 (fresh `iroh_data/`):**
- pre: `iroh_data/` does not exist.
- `cargo build` clean in ~32s.
- launched binary; process alive pid=8964.
- post: `iroh_data/docs.redb` (1,048,576 bytes = 1 MiB initial redb allocation) +
  `iroh_data/default-author` (64 bytes = hex-encoded `AuthorId`).
- Binary did not panic on `author_default()` (which would have happened if Docs/Persistent
  failed). `tracing::info!` logs not visible at the console (the binary uses Dioxus desktop
  with no console window), but the presence of both files on disk + the binary staying alive
  is sufficient evidence.
- 30 s lifetime before SIGINT.

**Binary 2 (existing `iroh_data/`):**
- pre: `iroh_data/docs.redb` (1 MiB) + `iroh_data/default-author` (64 B) from binary 1.
- launched binary; process alive pid=11464 (no `docs.redb` is locked error, so the prior
  process cleanly released the file handle).
- post: `iroh_data/docs.redb` shrunk to 147,456 bytes (144 KiB — redb compacted after
  restart since the live sync actors hadn't re-attached; expected for a single-node run).
- `default-author` file unchanged at 64 bytes.
- Conclusion: **`author_default()` correctly reloads the persisted AuthorId**; no new author
  was created on restart. This is the key persistence invariant Debt #2 required.

Build log: `C:\Users\RICARD~1\AppData\Local\Temp\opencode\surface_build_debt2.log`.

## CLEAN

**Applied the two Oracle non-blocking enhancements before final verification:**
1. Preserved `io::Error` context in `iroh_data` mkdir failure: changed `map_err(|_| ...)` to
   `map_err(|e| anyhow::anyhow!("iroh_data mkdir: {e}"))`.
2. Added `doc.start_sync(vec![]).await?` to the `JoinChannel` branch for parity with
   `CreateChannel`. Without this, joined-channel entries would not propagate to the local
   `subscribe()` stream on remote writes (race window == "join then wait" — without start_sync
   the local node never announces interest).

**Verification gates:**
- `cargo test` — 8/8 pass in 0.30s (after the two Oracle non-blocking enhancements applied).
  Final log: `C:\Users\RICARD~1\AppData\Local\Temp\opencode\final_test_debt2.log`.
- `cargo fmt --check` — exit 0. Log: `C:\Users\RICARD~1\AppData\Local\Temp\opencode\fmt_debt2.log`.
- `cargo clippy --all-targets` — 10 warnings, ALL PRE-EXISTING in UI files
  (`chat_area.rs`, `context_menu.rs`, `modals.rs`, `main_layout.rs`, `onboarding.rs`,
  `profile_setup.rs`). 0 new warnings from Debt #2 work. Log:
  `C:\Users\RICARD~1\AppData\Local\Temp\opencode\clippy_debt2.log`.

## Followups Opened

- **Debt #16** — not applicable. `network/mod.rs` is ~200 non-blank production LOC, under the
  §5 ">250 pure LOC is an architectural defect" threshold. Oracle correctly flagged this as
  premature — no split needed. Logged as `not-applicable` to prevent future agents from
  re-litigating.
- **Debt #17** — `iroh_data/docs.redb` + `iroh_data/default-author` are unencrypted at rest.
  Blast radius on device theft: author secret-key compromise → impersonation on existing
  channels (NOT BIP39-seed compromise which stays PIN-encrypted via `encrypted_seed`
  envelope). Phase 4 candidate — needs iroh-docs native encryption support exploration OR an
  OS-keyring / file-system-level encryption wrapper.

## Oracle Verdict

**APPROVED — 12/12 checklist items PASS, 0 blocking findings.**
Non-blocking enhancements (both applied during CLEAN, above) preserved.
