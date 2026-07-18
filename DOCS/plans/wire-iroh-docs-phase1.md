# PIN — Wire iroh-docs + persist state (Debt #2)

> LOOP-PROTOCOL plan. Owner: Sisyphus (GLM-5.2). Fecha: 2026-07-17.
> Authoritative source: `design.md` §7, §9 Phase 1 + Phase 2 step 1, §11 Debt #2.

## Goal

`NetworkManager` (`network/mod.rs`, 139 LOC) uses `Endpoint::builder(presets::N0).bind()`
and leaves `iroh_docs::ALPN` unintegrated: a placeholder `AuthorId` of all zeros,
`CreateChannel`/`JoinChannel` return a hardcoded `"dummy_ticket"` string, `SendMessage` is
`println!`-only, and `spawn_doc_listener` is noop. Network state is in-memory only and is
lost on restart. **Resolve Debt #2**:

1. Wire `iroh_docs::protocol::Docs` (memory mode for tests, persistent mode for prod) with
   `.accept(BLOBS_ALPN, ...).accept(GOSSIP_ALPN, ...).accept(DOCS_ALPN, docs)` on the Router.
2. Replace the dummy `AuthorId` with `docs.author_default().await?` (auto-created on first
   start, persisted across restarts when using `Docs::persistent(path)`).
3. Implement `CreateChannel` → `docs.create().await?` + `doc.share(...)` → emit
   `ChannelCreated { channel_id: namespace_id.to_string(), ticket_str: ticket.to_string() }`.
4. Implement `JoinChannel` → `DocTicket::from_str(&ticket_str)` → `docs.import(ticket).await?`
   → emit `ChannelJoined { channel_id }`.
5. Implement `SendMessage` → look up the `Doc` for `channel_id`, call
   `doc.set_bytes(author_id, key=timestamp_ns.to_be_bytes(), value=envelope).await?`. The
   envelope format is `{author_id_bytes:32}{content_bytes}` (no signing yet — signing is a
   separate ADR; defer to Phase 3 when DeviceKey wiring lands).
6. Implement `spawn_doc_listener` → `doc.subscribe().await?` returns
   `impl Stream<Item = Result<LiveEvent>>`. Spawn task that consumes the stream:
   on `LiveEvent::InsertLocal { entry }` or `InsertRemote { entry, .. }`, decode the
   envelope from `entry.content_hash()` (via `blobs.read_to_bytes(hash).await?`), emit
   `MessageReceived { channel_id, author, content }` to `ui_tx`.
7. Persist `iroh-docs` state to disk via `Docs::persistent(path)` where `path = "iroh_data"`
   (directory at project root, next to `openamity.redb`). The directory contains
   `docs.redb` (the iroh-docs replica store) and `default-author` (hex string of author id).
   Memory mode + persistent mode share the same API surface — implicit persistence switch
   per storage backend, no conditional code in NetworkManager body.

## Scope

### In scope
- Add `iroh-gossip` direct dep (currently transitive only) — pin to `"0.101"`.
- Tighten `iroh`, `iroh-docs`, `iroh-blobs` from `version = "*"` to concrete minors: `"1.0"`,
  `"0.101"`, `"0.103"` (partial Debt #14 close).
- Rewrite `network/mod.rs` with the canonical wiring from
  `iroh-docs-0.101.0/examples/setup.rs:1-37`.
- Add channel bookkeeping: `channels: Arc<RwLock<HashMap<String, Doc>>>` + `author: AuthorId`
  resolved on startup.
- Edit `main.rs` to pass an iroh_data path through to `NetworkManager::new`.
- 3+ async tests (`#[tokio::test]`) in `network/mod.rs::tests` exercising the public API
  (memory store mode for test isolation).
- SURFACE: 2 binary launches verify (a) no panic on fresh `iroh_data/` directory,
  (b) `iroh_data/docs.redb` file appears post-launch, (c) restart preserves NamespaceId set
  via `docs.list().await?` count > 0.
- CLEAN: `cargo fmt --check`, `cargo clippy --all-targets` (0 new warnings beyond pre-existing
  15), Oracle binding review (touches network + new dependency declaration — routing §6
  says "Never edit identity/keys.rs or storage/db.rs without Oracle review afterwards", which
  this work does NOT touch; Oracle consultation is best-practice, not strictly mandatory,
  given the new dep + new ALPN protocol surface).

### Out of scope (defer)
- UI integration of dynamic channel list (still hardcoded ServerRail/ChannelList — Debt #5).
- Real P2P cross-machine test (requires two physical peers + NAT traversal; defer to
  manual QA in Phase 1 Exit criteria — `design.md` §9 line 432-433).
- Message signing via DeviceKey (Ed25519). `set_bytes` accepts unsigned bytes today; the
  AuthorId in the entry is iroh-docs's own keypair, not the user's identity. Signing at the
  application layer (signing the value envelope with `identity::DeviceKey`) is a separate
  ADR — see `design.md` §4 Threat model "Application-layer E2EE is the design intent but
  is not yet implemented".
- `iroh-blobs` direct usage for avatars/attachments (Phase 3 per design.md §9).
- Migration of `Endpoint` to disk-backed mode (Endpoint is intentionally per-process:
  NodeId rotates per launch, peer routing handled via "DNS-like" lookup — out of scope
  here; the iroh-docs state we persist is the local replication substrate, NOT the
  Endpoint's NodeId).
- Tightening of the remaining 10 `*` deps in Cargo.toml (Debt #14 partial close — just the
  iroh family here).
- Establishing the `tests/` integration-test directory (Debt #10 — separate concern; new
  tests for Debt #2 stay as `#[cfg(test)] mod tests` inside `network/mod.rs`).

## Design decisions

### D1. NetworkManager constructor signature

**Decision**: Add `storage_path: Option<PathBuf>` parameter.

```rust
impl NetworkManager {
    pub async fn new(
        ui_tx: mpsc::Sender<NetworkMessage>,
        ui_rx: mpsc::Receiver<NetworkMessage>,
        storage_path: Option<PathBuf>,
    ) -> Result<Self>
}
```

- `None` → `Docs::memory()` (test isolation).
- `Some(dir)` → `Docs::persistent(dir)` (production; directory is created if missing via
  `std::fs::create_dir_all` before passing to `Docs::persistent`).

**Justification**: Same canonical API for both modes — only the `Docs` constructor differs.
Existing tests pattern (`storage/db.rs::temp_db_path()` with `AtomicU64` counter) doesn't
apply because docs state doesn't fit redb reuse — pairing Docs::memory with a fresh Endpoint
per test is sufficient.

### D2. ALPN wiring surface

**Decision**: Accept three ALPNs on the Router, following the canonical example
(`iroh-docs-0.101.0/examples/setup.rs:26-33`):

```rust
let builder = Router::builder(endpoint.clone());
let _router = builder
    .accept(BLOBS_ALPN, BlobsProtocol::new(&blobs, None))
    .accept(GOSSIP_ALPN, gossip)
    .accept(DOCS_ALPN, docs.clone())
    .spawn();
```

**Required deps** (declared explicitly — currently `iroh-gossip` is transitive-only):
- `iroh-blobs` (already in Cargo.toml as `"*"`, tighten to `"0.103"`)
- `iroh-gossip` (NOT in Cargo.toml; add as `"0.101"` — Debt #14 rule requires new deps be
  pinned to a concrete minor)

**Why all three ALPNs**: iroh-docs internally uses iroh-blobs for content-addressed storage
of entry values, and iroh-gossip for live sync between replica peers. Without accepting
these ALPNs, the `Docs::spawn` call returns Ok but no actual sync happens (peer connections
land on a closed protocol handler).

### D3. Engine + Docs construction

**Decision**: Use `Docs::builder()` (or `Docs::memory::() / Docs::persistent(path)`), then
`.spawn(endpoint, blobs_store, gossip).await?`. Concretely:

```rust
let blobs = MemStore::default();              // iroh_blobs::store::mem::MemStore
let gossip = Gossip::builder().spawn(endpoint.clone());
let docs = match &storage_path {
    None => Docs::memory(),
    Some(dir) => {
        std::fs::create_dir_all(dir).map_err(|_| "No se pudo crear dir iroh_data")?;
        Docs::persistent(dir.clone())
    }
}
.spawn(endpoint.clone(), (*blobs).clone(), gossip.clone())
.await?;
```

`Docs::spawn` returns `Docs` which is `Clone` and derefs to `DocsApi` — store the clone
in the NetworkManager struct for direct API calls.

**Critical**: `blobs: MemStore` is in-memory even in persistent-mode. This means the
actual *content* (message bytes) is not persisted across restarts — only the *entries*
(key + author + content_hash + size) are. On restart, the local node has the entries but
not the content blobs; sync with a peer that still has the content will re-download them.

**Justification for accepting content blob ephemeralness**: This is how iroh-docs is
designed to work — content is content-addressed and re-fetched on demand. For chat
history UX, this means: when you restart OpenAmity, your channel list reappears
(persisted) but the message bodies need to re-sync from a peer. For MVP this is
acceptable; if no peer is online after restart, history is "headers only" until they
rejoin. Phase 2-3 may add a persistent blobs store (`iroh_blobs::store::fs::Store`) to
avoid this; out of scope for Debt #2.

### D4. Channel state bookkeeping

**Decision**: Two new fields on `NetworkManager`:

```rust
pub struct NetworkManager {
    endpoint: Endpoint,
    docs: Docs,
    author: AuthorId,
    channels: Arc<RwLock<HashMap<String, Doc>>>,
    ui_tx: mpsc::Sender<NetworkMessage>,
    ui_rx: mpsc::Receiver<NetworkMessage>,
}
```

- `docs: Docs` — for creating/importing docs.
- `author: AuthorId` — resolved once at startup via `docs.author_default().await?`.
- `channels: Arc<RwLock<HashMap<String, Doc>>>` — maps `channel_id` (NamespaceId hex string)
  to the live `Doc` handle. `Doc` is `Clone + Send + Sync`, so the RwLock just guards the
  HashMap; concurrent reads of cloned Docs are fine.

**Why Arc<RwLock>**: The `run` future lives on one Tokio task, but `spawn_doc_listener`
spawns sub-tasks that also need a `Doc` clone. The HashMap itself is mutated only from
the `run` loop (insert on CreateChannel/JoinChannel). Reads happen from spawned listeners
that already captured a `Doc` clone at spawn time — so the RwLock contention is one writer,
zero readers at steady state. Confirmed Send+Sync via `iroh_docs::Doc` bounds.

### D5. Message key + value envelope

**Decision**:

```rust
// Key: lexicographically-sortable monotonic-ish sequence
let key = format!("msg:{:020}", SystemTime::now()
    .duration_since(UNIX_EPOCH).unwrap_or_default()
    .as_nanos());

// Value: {32 author_id}{4 content_len:u32_le}{content_bytes}
let mut value = Vec::with_capacity(32 + 4 + content.len());
value.extend_from_slice(author_id.as_ref());   // 32 bytes
value.extend_from_slice(&(content.len() as u32).to_le_bytes());
value.extend_from_slice(content.as_bytes());
```

**Justification**:
- `msg:{ns_timestamp}` keys preserve insertion-order scanning via the `get_many` query API
  ( alphabetical byte order = chronological). Monotonic across a single author.
  Collisions only if same author writes two messages within the same nanosecond — unlikely
  for human-paced chat; the last writer wins (CRDT semantics, not a bug).
- Including `author_id` in the value (alongside the iroh-docs entry's own AuthorId) gives
  redundancy: the iroh-docs entry-author is the *local* device's author; the in-envelope
  author_id is the *apparent* sender for UI display. They are the same in MVP (no
  identity-layer signing yet), but structurally separating them prepares for Phase 3.
- `content_len` prefix enables stream-decoding without serde — same manual length-prefix
  pattern used in `Profile::to_bytes` (Debt #4 GREEN phase). No new dep (avoids pulling
  `postcard` or `serde_json` into the network layer).

### D6. spawn_doc_listener implementation

**Decision**: Replace the noop body with a subscribe loop:

```rust
fn spawn_doc_listener(&self, channel_id: String, doc: Doc, ui_tx: mpsc::Sender<NetworkMessage>) {
    tokio::spawn(async move {
        let mut events = match doc.subscribe().await {
            Ok(s) => s,
            Err(e) => {
                let _ = ui_tx.send(NetworkMessage::Error {
                    message: format!("subscribe failed: {e}"),
                }).await;
                return;
            }
        };
        while let Some(ev) = events.next().await {
            match ev {
                Ok(LiveEvent::InsertLocal { entry }) |
                Ok(LiveEvent::InsertRemote { entry, .. }) => {
                    // decode envelope: skip 32-byte author_id, read u32_le content_len, read content
                    // (blobs are always local on InsertLocal; on InsertRemote may need to wait
                    //  for ContentReady event — for MVP, attempt read and ignore if Missing)
                    // emit MessageReceived { channel_id, author, content }
                }
                Ok(LiveEvent::SyncFinished(_)) | Ok(LiveEvent::NeighborUp(_)) |
                Ok(LiveEvent::NeighborDown(_)) | Ok(LiveEvent::PendingContentReady) |
                Ok(LiveEvent::ContentReady { .. }) => continue,
                Err(e) => {
                    let _ = ui_tx.send(NetworkMessage::Error {
                        message: format!("subscribe error: {e}"),
                    }).await;
                    return;
                }
            }
        }
    });
}
```

**Content retrieval challenge**: `entry.content_hash()` returns `iroh_blobs::Hash`. To read
the actual bytes, we need the blobs store — which lives on the `blobs: MemStore` local
variable inside `NetworkManager::new`. We need to thread `blobs: iroh_blobs::api::Store`
(or a clone of it — `iroh_blobs::store::mem::MemStore` is `Arc`-wrapped internally and
`Clone`) into the spawned listener.

**Sub-decision D6.1 — Thread a `blobs` clone into NetworkManager**:

```rust
pub struct NetworkManager {
    // ... existing
    blobs: iroh_blobs::store::mem::MemStore,
}
```

Then in spawn_doc_listener, the closure captures `blobs.clone()` and uses
`blobs.blobs().read_to_bytes(&hash).await?` to fetch content for an entry.

For `InsertRemote` events where `content_status == ContentStatus::Missing`, the bytes
won't be readable yet — skip and wait for the matching `ContentReady` event. Track a small
queue of "pending entries waiting for ContentReady" if needed; for MVP, simply skip and
let the user re-send if necessary. (Likely acceptable — eventual consistency CRDT.)

### D7. Storage path: `iroh_data/` at project root

**Decision**: `PathBuf::from("iroh_data")` relative to current working directory.
`std::fs::create_dir_all(&path)` before passing to `Docs::persistent`.

**Justification**:
- Mirrors the existing `openamity.redb` convention (also at project root, relative to CWD).
- When OpenAmity is eventually installed system-wide, this CWD-relative path becomes a
  bug — but that's also true for `openamity.redb`. Both should migrate to OS data dir
  (`dirs::data_dir()`) in a future debt item. Out of scope here.
- The directory contents (`docs.redb`, `default-author`) are part of OpenAmity's user-
  specific state and must be `.gitignore`'d when the repo initializes (Debt #10 territory).

**Safety**: `create_dir_all` is idempotent — safe to call on every startup whether the
directory exists or not.

### D8. Test strategy

**Decision**: Three async tests in `network/mod.rs::tests`:

```rust
#[tokio::test]
async fn create_channel_returns_real_ticket() {
    let (ui_tx, mut ui_rx) = mpsc::channel(100);
    let (network_tx, network_rx) = mpsc::channel(100);
    let nm = NetworkManager::new(network_tx, network_rx, None).await.expect("nm");
    // Trigger CreateChannel via internal handler (don't spin up run loop)
    nm.handle_ui_message(NetworkMessage::CreateChannel).await.expect("create");
    let msg = ui_rx.recv().await.expect("event");
    match msg {
        NetworkMessage::ChannelCreated { channel_id, ticket_str } => {
            assert!(!channel_id.is_empty(), "channel_id should be NamespaceId hex");
            // DocTicket impls FromStr; verify ticket round-trips
            let ticket: DocTicket = ticket_str.parse().expect("parseable ticket");
            assert!(!ticket.nodes.is_empty(), "ticket includes the local node");
        }
        other => panic!("expected ChannelCreated, got {other:?}"),
    }
}

#[tokio::test]
async fn send_message_emits_message_received() {
    let (ui_tx, mut ui_rx) = mpsc::channel(100);
    let (network_tx, network_rx) = mpsc::channel(100);
    let nm = NetworkManager::new(network_tx.clone(), network_rx, None).await.expect("nm");
    nm.handle_ui_message(NetworkMessage::CreateChannel).await.expect("create");
    let channel_id = match ui_rx.recv().await.unwrap() {
        NetworkMessage::ChannelCreated { channel_id, .. } => channel_id,
        _ => panic!("expected ChannelCreated"),
    };
    nm.handle_ui_message(NetworkMessage::SendMessage {
        channel_id: channel_id.clone(),
        content: "hello world".to_string(),
    }).await.expect("send");
    // The subscribe loop fires InsertLocal → MessageReceived
    let msg = tokio::time::timeout(Duration::from_secs(2), ui_rx.recv())
        .await.expect("timed out").expect("event");
    match msg {
        NetworkMessage::MessageReceived { channel_id: cid, author, content } => {
            assert_eq!(cid, channel_id);
            assert_eq!(content, "hello world");
            assert!(!author.is_empty());
        }
        other => panic!("expected MessageReceived, got {other:?}"),
    }
}

#[tokio::test]
async fn persist_mode_creates_docs_redb() {
    let tmp = tempdir();  // via std::env::temp_dir + atomic counter (existing pattern)
    let (ui_tx, _ui_rx) = mpsc::channel(100);
    let (network_tx, network_rx) = mpsc::channel(100);
    let _nm = NetworkManager::new(network_tx, network_rx, Some(tmp.path().to_path_buf()))
        .await.expect("nm");
    assert!(tmp.path().join("docs.redb").exists(), "docs.redb should be created");
    assert!(tmp.path().join("default-author").exists(), "default-author file should exist");
}
```

**Why these three**: They cover the three close-the-loop checks:
1. `CreateChannel` produces a real ticket (round-trips through `DocTicket::from_str`).
2. `SendMessage` emits `MessageReceived` to the UI channel — full loop via `set_bytes →
   subscribe → InsertLocal → MessageReceived`.
3. Persistence mode actually writes the expected files to disk.

**Cross-process / cross-peer test**: deferred to SURFACE (binary launches + manual two-
instance verification). Per design.md §9 Phase 1 exit criteria, this is the manual bar.

**Test isolation**: Each test creates its own `NetworkManager` with `None` (memory store)
or a unique `tempdir` path. Parallel test execution is safe — no shared state between
NetworkManagers. Each one spins its own `Endpoint`, `Docs`, `Gossip`, `blobs::MemStore`.

### D9. `Endpoint` memory vs persistent (NOT the same as `Docs` memory vs persistent)

**Decision**: Leave `Endpoint::builder(presets::N0).bind().await?` as-is (default Endpoint
storage).

**Justification**:
- `Endpoint` is the QUIC connection layer + NodeId. Its state (active connections, relay
  bindings) is per-process by design.
- The "persistence" goal of Debt #2 is about iroh-**docs** state (replicas, entries,
  authors), which lives in the `Docs::persistent(path)` store, NOT in the Endpoint.
- Per-node identity (Endpoint's NodeId) rotating on restart is acceptable for the
  current threat model (`THREAT_MODEL.md` does not require stable NodeId across
  restarts — peers re-discover via tickets or out-of-band exchange).

**If we later want stable NodeId**: would need `iroh::Endpoint::builder().secret_key(...)`
passing a persistent `SecretKey`. Out of scope — surfaces as a new Debt item if needed.

### D10. Author persistence model

**Decision**: Use `docs.author_default().await?` exclusively — never manually call
`author_create()`. The default author:
- In memory mode: created once at startup, lives for the process lifetime.
- In persistent mode: created on first startup, hex-encoded in
  `iroh_data/default-author` file, reloaded on subsequent startups.

Replaces the current placeholder `AuthorId::from_str("000...0")` (`network/mod.rs:59-60`).

**Justification**: Simpler than tracking multiple authors. The default-author mechanism
matches the design intent for a single-user-per-install app. Multiple-author support is
useful for multi-identity clients (e.g., separate work/personal identities) — out of
scope for OpenAmity MVP.

### D11. DocTicket serialization format

**Decision**: Use `DocTicket`'s built-in `Display` + `FromStr` impls (provided by
`iroh_tickets::Ticket` derive; verified in `iroh-docs-0.101.0/src/ticket.rs:10-64`).
No manual serialization — `ticket.to_string()` for TX, `s.parse::<DocTicket>()?` for RX.

**Justification**: The `derive_more::Display` impl produces a base32-encoded string with
a `"doc"` prefix — shareable out-of-band (chat, QR code, etc.). Reverse round-trips
cleanly. The wire format is postcard-encoded `TicketWireFormat::Variant0(DocTicket)` per
`ticket.rs:24-46`.

### D12. Error handling

**Decision**: Keep `anyhow::Result` in `NetworkManager`. The current code uses `anyhow`
already (`use anyhow::Result;` at line 1, `Result<Self>` and `Result<()>` in signatures).

- `handle_ui_message` already returns `Result<()>`; on `Err`, `run` emits
  `NetworkMessage::Error { message: e.to_string() }` to ui_tx — keep this pattern.
- New `Storage path not found` errors are converted via `.map_err(|_| "static str")` for
  the directory creation, then bubbled as anyhow::Error via `?` — consistent with the
  storage/db.rs pattern (which still uses `&'static str` for in-module errors; the network
  layer wraps them via anyhow's auto-conversion).

No new error type introduced (no `thiserror` per AGENTS.md §5).

### D13. `Runtime::new().unwrap()` in main.rs remains (Debt #7)

**Decision**: Not touched by Debt #2. The `std::thread::spawn(move || { let rt = tokio::runtime::Runtime::new().unwrap(); ... })` block in `main.rs:29-37` stays as-is.
The `.unwrap()` is Debt #7 (Phase 3, graceful user-visible error). Our work adds the
`storage_path` argument to the `NetworkManager::new` call inside this block, but does
NOT introduce new `.unwrap()`/`.expect()` in production paths (per AGENTS.md §5).

The two existing `.unwrap()` call sites we add (in tests only — `tempdir()` creation
errors propagate via `?`) are zero — Debt #13 unchanged.

### D14. Cargo.toml dependency hygiene (partial Debt #14 close)

**Decision**: 

```toml
# Before:
iroh = "*"
iroh-docs = "*"
iroh-blobs = "*"
# iroh-gossip not declared

# After:
iroh = "1.0"
iroh-docs = "0.101"
iroh-blobs = "0.103"
iroh-gossip = "0.101"   # NEW — was transitive-only
```

**Versions resolved from `Cargo.lock`**: iroh 1.0.2 → `"1.0"`, iroh-docs 0.101.0 →
`"0.101"`, iroh-blobs 0.103.0 → `"0.103"`, iroh-gossip 0.101.0 → `"0.101"`.

**Justification**: AGENTS.md §2 dependency hygiene rule: "Forbidden for new dependencies
and must be tightened incrementally for existing ones. Pin to a concrete minor version
before adding new code that depends on them." Our new code adds `use iroh_gossip::*` —
hence `iroh-gossip` MUST be declared as a direct dep AND pinned. The iroh-blobs/iroh/
iroh-docs tightening is paired cleanup (we're touching this dep block).

**Cargo.lock re-resolution risk**: Minimal — pinning to minors that already match Cargo.lock
won't trigger new resolution. Adding `iroh-gossip = "0.101"` resolves to the same version
already pulled transitively, no new download. Secondary deps unaffected.

### D15. UI integration scope (NOT for Debt #2)

**Decision**: Close the network loop only. The UI (`chat_area.rs`) already calls
`bridge.tx.try_send(SendMessage { channel_id: "general", content })` (Debt #3 GREEN).
Today `channel_id` is a hardcoded literal string from `channel_list.rs` — the network
layer will treat it as a NamespaceId hex string and fail to find a matching `Doc` in the
`channels` HashMap. The error surfaces as `NetworkMessage::Error { "channel not found" }`
to the UI; local echo still works (Debt #3 GREEN) so the message visibly appears in chat.

**Justification**: design.md §9 Phase 1 step 3 (Debt #2) is network-only. Step 5 (Debt #5)
replaces hardcoded channel lists with redb-backed server/channel tables, at which point
the UI's `channel_id` matches the `docs.create()` hex string. Mixing both in Debt #2
would blow scope.

**This means**: end-to-end functional chat does NOT work after Debt #2 alone. The Phase 1
exit criteria ("two OpenAmity instances exchange visible text messages") requires Debt #5
to also be closed. design.md §9 Phase 1 step ordering confirms this.

## Architecture summary

```
main.rs                    app.rs                     network/mod.rs
─────────                  ──────                     ───────────────
mpsc channels              UI_BRIDGE: OnceLock        NetworkManager {
(UI_BRIDGE wiring)        (ui_tx, ui_rx)               endpoint,
                          STORAGE: OnceLock             docs: Docs,
                          SESSION_KEY: OnceLock         author: AuthorId,
                                                         channels: RwLock<HashMap<String, Doc>>,
                                                         blobs: MemStore,
                                                         ui_tx, ui_rx,
                                                       }
                                                       new(ui_tx, ui_rx, storage_path: Option<PathBuf>)
                                                       run() — select! loop
                                                       handle_ui_message(CreateChannel|JoinChannel|SendMessage)
                                                       spawn_doc_listener(channel_id, doc, ui_tx)

storage/db.rs              identity/keys.rs            ui/screens/...
─────────────              ────────────────            ─────────────
openamity.redb             SessionKey + SecureRootKey  (no changes from Debt #4)

iroh_data/                 Cargo.toml
──────────                 ──────────
docs.redb                  iroh = "1.0"
default-author             iroh-docs = "0.101"
                           iroh-blobs = "0.103"
                           iroh-gossip = "0.101"   ← NEW
```

## File structure (creation/modification)

| File | Action | LOC delta |
|---|---|---|
| `Cargo.toml` | Modify: tighten 3 deps + add `iroh-gossip` | +1 line |
| `src/network/mod.rs` | Rewrite: real Docs wiring, channel bookkeeping, async subscribe listener | ~+250 LOC (139 → ~390) |
| `src/main.rs` | Modify: pass `Some(PathBuf::from("iroh_data"))` to NetworkManager::new | +1 line |
| `DOCS/evidence/notepad-wire-iroh-docs-phase1.md` | Create: SURFACE evidence | new file |
| `design.md` | Edit: §7.1 update to "wired", §11 Debt #2 → RESOLVED | inline |
| `AGENTS.md` | Edit: gap #2 marked RESOLVED | inline |

**Note**: `network/mod.rs` from ~139 LOC → ~390 LOC crosses the AGENTS.md §5 file-size limit
("Any source file > 250 pure LOC is an architectural defect"). **Mitigation**: planned
refactor (Debt #16, to be logged during CLOSE) splits NetworkManager into:
- `network/mod.rs` — re-exports
- `network/manager.rs` — NetworkManager struct + new + run
- `network/messages.rs` — NetworkMessage enum
- `network/doc_listener.rs` — spawn_doc_listener + envelope decode
- `network/bridge.rs` — error path helpers

For Debt #2 GREEN phase: deliver as a single file (faster iteration, smaller diff).
Log the split as Debt #16 in design.md §11. Execute the split as a follow-up task post-
Debt #2 CLOSE. (Don't multiply scopes.)

## Tasks

### RED phase: failing tests surface the API gap

**Files**:
- Modify: `src/network/mod.rs:215` (append `#[cfg(test)] mod tests { ... }` at bottom)

- [ ] **Step R1: Write failing test `create_channel_returns_real_ticket`**

Append to `network/mod.rs`:

```rust
#[cfg(test)]
mod tests {
    use super::*;
    use std::time::Duration;
    use tokio::time::timeout;

    #[tokio::test]
    async fn create_channel_returns_real_ticket() {
        let (ui_tx, mut ui_rx) = mpsc::channel(100);
        let (network_tx, network_rx) = mpsc::channel(100);
        let nm = NetworkManager::new(network_tx, network_rx, None)
            .await
            .expect("nm init");
        nm.handle_ui_message(NetworkMessage::CreateChannel)
            .await
            .expect("create");
        let msg = timeout(Duration::from_secs(2), ui_rx.recv())
            .await
            .expect("timed out")
            .expect("event");
        match msg {
            NetworkMessage::ChannelCreated { channel_id, ticket_str } => {
                assert!(!channel_id.is_empty());
                let _ticket: DocTicket = ticket_str.parse().expect("parseable ticket");
            }
            other => panic!("expected ChannelCreated, got {other:?}"),
        }
    }
}
```

- [ ] **Step R2: Add second failing test `send_message_emits_message_received`**

Same `mod tests`:

```rust
    #[tokio::test]
    async fn send_message_emits_message_received() {
        let (ui_tx, mut ui_rx) = mpsc::channel(100);
        let (network_tx, network_rx) = mpsc::channel(100);
        let nm = NetworkManager::new(network_tx, network_rx, None)
            .await
            .expect("nm init");
        nm.handle_ui_message(NetworkMessage::CreateChannel)
            .await
            .expect("create");
        let channel_id = match timeout(Duration::from_secs(2), ui_rx.recv())
            .await
            .expect("timed out")
            .expect("event")
        {
            NetworkMessage::ChannelCreated { channel_id, .. } => channel_id,
            other => panic!("expected ChannelCreated, got {other:?}"),
        };
        nm.handle_ui_message(NetworkMessage::SendMessage {
            channel_id: channel_id.clone(),
            content: "hello world".to_string(),
        })
        .await
        .expect("send");
        let msg = timeout(Duration::from_secs(2), ui_rx.recv())
            .await
            .expect("timed out")
            .expect("event");
        match msg {
            NetworkMessage::MessageReceived { channel_id: cid, content, .. } => {
                assert_eq!(cid, channel_id);
                assert_eq!(content, "hello world");
            }
            other => panic!("expected MessageReceived, got {other:?}"),
        }
    }
```

- [ ] **Step R3: Add third failing test `persist_mode_creates_docs_redb`**

```rust
    #[tokio::test]
    async fn persist_mode_creates_docs_redb() {
        use std::sync::atomic::{AtomicU64, Ordering};
        static SEQ: AtomicU64 = AtomicU64::new(0);
        let seq = SEQ.fetch_add(1, Ordering::SeqCst);
        let mut dir = std::env::temp_dir();
        dir.push(format!("openamity_iroh_test_{}_{}", std::process::id(), seq));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).expect("mkdtemp");

        let (ui_tx, _ui_rx) = mpsc::channel(100);
        let (network_tx, network_rx) = mpsc::channel(100);
        let nm = NetworkManager::new(network_tx, network_rx, Some(dir.clone()))
            .await
            .expect("nm init");
        assert!(dir.join("docs.redb").exists(), "docs.redb missing");
        assert!(dir.join("default-author").exists(), "default-author missing");
        // Drop nm so file handles close before cleanup
        drop(nm);
        let _ = std::fs::remove_dir_all(&dir);
    }
```

- [ ] **Step R4: Run `cargo check --tests` and capture errors**

Run (via general subagent — avoids Sisyphus bash hallucination):

```bash
cargo check --tests 2>&1 | C:\Users\RICARD~1\AppData\Local\Temp\opencode\red_check_debt2.log
```

Expected output:
- 3 errors minimum (the tests reference methods/fns that don't exist yet on NetworkManager).
- Specifically: `handle_ui_message` returns `Result<()>` today with the stubbed body, so
  the test will compile but the assertions will FAIL at runtime — that's fine, ran via
  `cargo test`, not `cargo check`. Actually since the test types match (channel_id and
  ticket_str fields exist on the enum), `cargo check --tests` will PASS. The RED check is
  about `cargo test` failing the three new assertions:
  - `ticket_str.parse()` fails (current `ticket_str = "dummy_ticket"`)
  - `MessageReceived` never arrives (current `spawn_doc_listener` is noop)
  - `docs.redb` doesn't exist (current `Docs::memory()` mode, no persistent path)
- So the actual RED step is `cargo test --no-run` to ensure compilation success, then
  `cargo test` to confirm the 3 failing assertions.

- [ ] **Step R5: Run `cargo test` and confirm RED**

Expected test failures (all 3 new tests fail, 5 pre-existing tests pass):
- `create_channel_returns_real_ticket` — `"dummy_ticket".parse::<DocTicket>()` errors
- `send_message_emits_message_received` — panicked at "timed out"
- `persist_mode_creates_docs_redb` — `docs.redb missing` panic

Log captured at `C:\Users\RICARD~1\AppData\Local\Temp\opencode\red_test_debt2.log`.

### GREEN phase: minimum implementation to pass

**Files**:
- Modify: `Cargo.toml` (deps)
- Modify: `src/network/mod.rs` (full rewrite of body)
- Modify: `src/main.rs` (storage_path arg)

- [ ] **Step G1: Update `Cargo.toml` deps**

```toml
# Network and sync
iroh = "1.0"
iroh-docs = "0.101"
iroh-blobs = "0.103"
iroh-gossip = "0.101"
```

- [ ] **Step G2: Rewrite `network/mod.rs`**

Replace entire file content with:

```rust
use anyhow::Result;
use futures::StreamExt;
use iroh::{endpoint::presets, protocol::Router, Endpoint};
use iroh_blobs::{store::mem::MemStore, BlobsProtocol, ALPN as BLOBS_ALPN};
use iroh_docs::{protocol::Docs, AuthorId, DocTicket, LiveEvent, ALPN as DOCS_ALPN};
use iroh_gossip::{net::Gossip, ALPN as GOSSIP_ALPN};
use std::{
    collections::HashMap,
    path::PathBuf,
    sync::{Arc, RwLock},
    time::{SystemTime, UNIX_EPOCH},
};
use tokio::sync::mpsc;

#[derive(Debug, Clone)]
pub enum NetworkMessage {
    CreateChannel,
    JoinChannel { ticket_str: String },
    SendMessage { channel_id: String, content: String },

    ChannelCreated { channel_id: String, ticket_str: String },
    ChannelJoined { channel_id: String },
    MessageReceived { channel_id: String, author: String, content: String },
    Error { message: String },
}

pub struct NetworkManager {
    #[allow(dead_code)]
    endpoint: Endpoint,
    docs: Docs,
    blobs: MemStore,
    author: AuthorId,
    channels: Arc<RwLock<HashMap<String, iroh_docs::api::Doc>>>,
    ui_tx: mpsc::Sender<NetworkMessage>,
    ui_rx: mpsc::Receiver<NetworkMessage>,
}

impl NetworkManager {
    pub async fn new(
        ui_tx: mpsc::Sender<NetworkMessage>,
        ui_rx: mpsc::Receiver<NetworkMessage>,
        storage_path: Option<PathBuf>,
    ) -> Result<Self> {
        let endpoint = Endpoint::builder(presets::N0).bind().await?;

        let blobs = MemStore::default();
        let gossip = Gossip::builder().spawn(endpoint.clone());

        let docs_builder = match &storage_path {
            None => Docs::memory(),
            Some(dir) => {
                std::fs::create_dir_all(dir).map_err(|_| "No se pudo crear dir iroh_data")?;
                Docs::persistent(dir.clone())
            }
        };
        let docs = docs_builder
            .spawn(endpoint.clone(), (*blobs).clone(), gossip.clone())
            .await?;

        let _router = Router::builder(endpoint.clone())
            .accept(BLOBS_ALPN, BlobsProtocol::new(&blobs, None))
            .accept(GOSSIP_ALPN, gossip)
            .accept(DOCS_ALPN, docs.clone())
            .spawn();

        let author = docs.author_default().await?;

        Ok(Self {
            endpoint,
            docs,
            blobs,
            author,
            channels: Arc::new(RwLock::new(HashMap::new())),
            ui_tx,
            ui_rx,
        })
    }

    pub async fn run(mut self) {
        loop {
            tokio::select! {
                Some(msg) = self.ui_rx.recv() => {
                    if let Err(e) = self.handle_ui_message(msg).await {
                        let _ = self.ui_tx.send(NetworkMessage::Error { message: e.to_string() }).await;
                    }
                }
            }
        }
    }

    async fn handle_ui_message(&mut self, msg: NetworkMessage) -> Result<()> {
        match msg {
            NetworkMessage::CreateChannel => {
                let doc = self.docs.create().await?;
                let channel_id = doc.id().to_string();
                let ticket = doc
                    .share(iroh_docs::ShareMode::Shared, Default::default())
                    .await?;
                self.channels
                    .write()
                    .map_err(|_| "channels lock poisoned")?
                    .insert(channel_id.clone(), doc.clone());
                self.ui_tx
                    .send(NetworkMessage::ChannelCreated {
                        channel_id: channel_id.clone(),
                        ticket_str: ticket.to_string(),
                    })
                    .await
                    .ok();
                self.spawn_doc_listener(channel_id, doc);
            }
            NetworkMessage::JoinChannel { ticket_str } => {
                let ticket: DocTicket = ticket_str.parse()?;
                let doc = self.docs.import(ticket).await?;
                let channel_id = doc.id().to_string();
                self.channels
                    .write()
                    .map_err(|_| "channels lock poisoned")?
                    .insert(channel_id.clone(), doc.clone());
                self.ui_tx
                    .send(NetworkMessage::ChannelJoined {
                        channel_id: channel_id.clone(),
                    })
                    .await
                    .ok();
                self.spawn_doc_listener(channel_id, doc);
            }
            NetworkMessage::SendMessage { channel_id, content } => {
                let doc = self
                    .channels
                    .read()
                    .map_err(|_| "channels lock poisoned")?
                    .get(&channel_id)
                    .cloned()
                    .ok_or_else(|| anyhow::anyhow!("channel not found: {}", channel_id))?;
                let key = format!(
                    "msg:{:020}",
                    SystemTime::now()
                        .duration_since(UNIX_EPOCH)
                        .map(|d| d.as_nanos())
                        .unwrap_or_default()
                );
                let mut value = Vec::with_capacity(32 + 4 + content.len());
                value.extend_from_slice(self.author.as_ref());
                value.extend_from_slice(&(content.len() as u32).to_le_bytes());
                value.extend_from_slice(content.as_bytes());
                doc.set_bytes(self.author, key, value).await?;
            }
            _ => {}
        }
        Ok(())
    }

    fn spawn_doc_listener(&self, channel_id: String, doc: iroh_docs::api::Doc) {
        let ui_tx = self.ui_tx.clone();
        let blobs = self.blobs.clone();
        tokio::spawn(async move {
            let mut events = match doc.subscribe().await {
                Ok(s) => s,
                Err(e) => {
                    let _ = ui_tx
                        .send(NetworkMessage::Error {
                            message: format!("subscribe failed: {e}"),
                        })
                        .await;
                    return;
                }
            };
            while let Some(ev) = events.next().await {
                match ev {
                    Ok(LiveEvent::InsertLocal { entry }) => {
                        if let Some(msg) = decode_entry(&blobs, &entry, &channel_id).await {
                            let _ = ui_tx.send(msg).await;
                        }
                    }
                    Ok(LiveEvent::InsertRemote { entry, .. }) => {
                        if let Some(msg) = decode_entry(&blobs, &entry, &channel_id).await {
                            let _ = ui_tx.send(msg).await;
                        }
                    }
                    Ok(_) => continue,
                    Err(e) => {
                        let _ = ui_tx
                            .send(NetworkMessage::Error {
                                message: format!("subscribe error: {e}"),
                            })
                            .await;
                        return;
                    }
                }
            }
        });
    }
}

async fn decode_entry(
    blobs: &MemStore,
    entry: &iroh_docs::Entry,
    channel_id: &str,
) -> Option<NetworkMessage> {
    let hash = entry.content_hash();
    let bytes = match blobs.blobs().read_to_bytes(&hash).await {
        Ok(b) => b,
        Err(_) => return None, // blob missing — wait for ContentReady (unhandled for MVP)
    };
    if bytes.len() < 32 + 4 {
        return None;
    }
    let author_id_bytes: &[u8; 32] = bytes[0..32].try_into().ok()?;
    let author = iroh_docs::AuthorId::from_bytes(*author_id_bytes);
    let content_len = u32::from_le_bytes([
        bytes[32], bytes[33], bytes[34], bytes[35],
    ]) as usize;
    if bytes.len() < 32 + 4 + content_len {
        return None;
    }
    let content = String::from_utf8(bytes[36..36 + content_len].to_vec()).ok()?;
    Some(NetworkMessage::MessageReceived {
        channel_id: channel_id.to_string(),
        author: author.to_string(),
        content,
    })
}
```

Plus the `#[cfg(test)] mod tests { ... }` block from R1-R3.

- [ ] **Step G3: Update `main.rs` to thread storage path**

```rust
// in main.rs (replace network_manager spawn block):
std::thread::spawn(move || {
    let rt = tokio::runtime::Runtime::new().unwrap();
    rt.block_on(async move {
        match network::NetworkManager::new(
            network_tx,
            network_rx,
            Some(std::path::PathBuf::from("iroh_data")),
        ).await {
            Ok(nm) => nm.run().await,
            Err(e) => tracing::error!("NetworkManager init failed: {e:?}"),
        }
    });
});
```

- [ ] **Step G4: Run `cargo check --tests`, fix API mismatches**

Likely adjustments:
- `AuthorId::from_bytes` may not be the right method name (might be `AuthorId::from(--[u8;32]--)` or via `From<&[u8;32]>`).
- `blobs.blobs().read_to_bytes(&hash).await` — verify method name on `MemStore` API.
- `doc.share(ShareMode::Shared, ...)` — verify `ShareMode` import path and constructor.
- `Doc` API importing as `iroh_docs::api::Doc` may need explicit re-export — check lib.rs.
- `Entry` import path (`iroh_docs::Entry` — should be re-exported per lib.rs line 57).

In the worst case, iterate G4-G5 until `cargo check --tests` passes (0 errors), then run
`cargo test`. The test bodies themselves may surface bugs (e.g. AuthorId encoding,
envelope decode) — iterate.

- [ ] **Step G5: Run `cargo test` — all 8 tests pass**

Expected: 5 pre-existing (storage/db.rs ×3, app.rs ×2) + 3 new = 8 total, all PASS.

If failures, iterate on the GREEN implementation:
- Hangs/timing out in `send_message_emits_message_received` → may need poll-the-doc
  instead of relying on `subscribe()` (or delay before sending) — event loop ordering.
- `ticket_str.parse()` errors → check that `DocTicket` Display produces a parseable string
  in our environment (iroh-tickets feature flag).
- Persistence test fails with "docs.redb missing" → `Docs::persistent(path)` expects a
  directory, then internally does `Store::persistent(path.join("docs.redb"))`. Verify
  the exact file path matching. May also need `let _ = docs;` to keep the engine alive
  until assertion (cf. Step R3's `drop(nm)`).

### SURFACE phase: binary launch + persistence verification

- [ ] **Step S1: `cargo build` clean (no warnings beyond pre-existing 15)**

```bash
cargo build 2>&1 | C:\Users\RICARD~1\AppData\Local\Temp\opencode\surface_build_debt2.log
```

Expected: `Finished `dev` profile [unoptimized + debuginfo] target(s) in N s`.

- [ ] **Step S2: Fresh `iroh_data/` binary launch — no panic, files created**

```powershell
# Remove iroh_data if exists
if (Test-Path iroh_data) { Remove-Item iroh_data -Recurse -Force }
$proc = Start-Process -FilePath ".\target\debug\openamity.exe" -PassThru
Start-Sleep -Seconds 8
if (-not $proc.HasExited) {
    Write-Output "ALIVE pid=$($proc.Id)"
    Stop-Process -Id $proc.Id -Force
} else {
    Write-Output "DEAD exit=$($proc.ExitCode)"
}
Test-Path iroh_data\docs.redb
Test-Path iroh_data\default-author
```

Expected: ALIVE + True + True.

- [ ] **Step S3: Existing `iroh_data/` binary launch — restart preserves state, no panic**

```powershell
# iroh_data/ exists from S2 with docs.redb + default-author
$proc = Start-Process -FilePath ".\target\debug\openamity.exe" -PassThru
Start-Sleep -Seconds 6
if (-not $proc.HasExited) {
    Write-Output "RESTART ALIVE pid=$($proc.Id)"
    Stop-Process -Id $proc.Id -Force
} else {
    Write-Output "RESTART DEAD exit=$($proc.ExitCode)"
}
```

Expected: RESTART ALIVE.

If `iroh_data/docs.redb` is locked by S2's process (we should have killed it cleanly, but
just in case), the S3 launch may panic on redb lock. Workaround: ensure S2's process
is fully gone before S3 launches.

Log all SURFACE output to `surface_debt2.log` (build, S2, S3 phases).

### CLEAN phase: fmt + clippy + Oracle binding review

- [ ] **Step C1: `cargo fmt --check` clean**

If not clean, `cargo fmt` to fix.

- [ ] **Step C2: `cargo clippy --all-targets` — 0 new warnings beyond 15 pre-existing**

Compare against existing baseline (15 warnings) captured during Debt #4 CLEAN.

- [ ] **Step C3: Oracle binding review (subagent)**

Dispatch a `general` subagent with Oracle persona + skills `m15-anti-pattern` +
`rust-best-practices` + `rust-async-patterns`. Provide:
- Full diff of `network/mod.rs` (before/after)
- Cargo.toml diff (dep tightening)
- main.rs diff
- This PIN plan file
- All test outputs (RED log + GREEN test log + SURFACE log + clippy + fmt)

**Oracle checklist**:
1. `NetworkManager::new` API: signature correctness, error propagation on
   `create_dir_all`, no hiding of disk errors.
2. ALPN wiring: all three (`BLOBS_ALPN`, `GOSSIP_ALPN`, `DOCS_ALPN`) accepted in the
   correct order with correct handler types.
3. Channel bookkeeping: `Arc<RwLock<HashMap<String, Doc>>>` Send+Sync verification via
   `iroh_docs::api::Doc` bounds. Poison-error handling rationale (`map_err(|_| "lock
   poisoned")` — acceptable structural once-only pattern).
4. `spawn_doc_listener` ownership: captures `blobs: MemStore` clone + `ui_tx` clone —
   no lifetime leaks. Memoized per-channel-creation.
5. Message envelope decode: handles truncation, malformed author_id/content_len, UTF-8
   failure — falls back to `None` (silent skip), no panic.
6. `Endpoint` not persisted by design (D9) — verify threat-model boundary. NodeId
   rotates per restart per design.md §7.3.
7. Persistent `docs.redb` encryption-at-rest status — currently NO envelope encryption
   on `docs.redb` (unlike `openamity.redb` which has XChaCha20-Poly1305 envelope). The
   threat model includes "device stolen" — iroh-docs replica data is unencrypted at rest.
   Confirm: acceptable for MVP, log as new Debt #17 (disk-encryption of iroh-docs store)
   for Phase 4 hardening.
8. Cargo.toml dep tightening (D14): iroh family minors match Cargo.lock — no resolution
   shifts.
9. No `unwrap()`/`expect()` in production paths beyond the existing Debt #7 + Debt #13
   tracked sites.
10. Test isolation: parallel test safety — unique tempdir per persist_mode test via
    AtomicU64 counter (mirrors storage/db.rs::temp_db_path pattern).
11. Memory store in `blobs: MemStore` even in persistent mode (D3 noted consequence) —
    content blobs are ephemeral, only doc entries persist. Confirm not a regression
    vs. design intent.
12. The unused `endpoint` field annotation `#[allow(dead_code)]` — necessary because
    endpoint is needed for `_router` to stay alive (drop order); confirm drop semantics
    won't accidentally tear down the Endpoint while the Router is still running.

### CLOSE phase: notepad + design.md + AGENTS.md sync

- [ ] **Step CL1: Write `DOCS/evidence/notepad-wire-iroh-docs-phase1.md`**

Final state capture: phases executed, Oracle verdict, evidence logs location, deviations
from plan, new debts logged (#16 file-split, #17 docs.redb disk encryption).

- [ ] **Step CL2: Update `design.md` §11 Debt #2 → RESOLVED** + log new Debt #16, #17

```
| 2 | NetworkManager in-memory only; state lost on restart | `network/mod.rs:42` | accept `iroh_docs::ALPN`, hold `Docs` handle, persistent iroh stores | **resolved 2026-07-17** (Docs::memory/persistent wired, ALPN accept for BLOBS/GOSSIP/DOCS, real create/import/set_bytes/subscribe, author_default, iroh_data/ docs.redb persists across restart; 3 new tests pass; Oracle APPROVED) |
| 16 | `network/mod.rs` grew past 250-LOC size limit post Debt #2 | `network/mod.rs` | split into `manager.rs` + `messages.rs` + `doc_listener.rs` + `bridge.rs` | open, Phase 1 follow-up |
| 17 | `iroh_data/docs.redb` has no encryption-at-rest | `network/mod.rs::new` (Docs::persistent) | apply XChaCha20-Poly1305 envelope or use iroh-docs native encryption if supported | open, Phase 4 |
```

Also update `design.md` §7.1 "Currently built" → reflect the new wiring.

- [ ] **Step CL3: Update `AGENTS.md` gap list #2 → RESOLVED**

```
2. **`NetworkManager` is in-memory only.** ~~`Node::memory()` state is lost on restart,
   contradicting the design...~~
   **RESOLVED 2026-07-17.** `Docs::memory()` for tests, `Docs::persistent(iroh_data/)`
   for prod. ALPNs `BLOBS_GOSSIP_DOCS` accepted on Router. Real `docs.create`/`import`/
   `set_bytes`/`subscribe`. Default author persisted via `author_default()`. See
   `design.md` §11 Debt #2.
```

Also update `AGENTS.md` §4 file inventory LOC count for `network/mod.rs` (139 → ~390),
plus §11 gap #2. Mention new Debt #16, #17 in design.md §11 if needed.

- [ ] **Step CL4: Update `design.md` §3 file inventory** (network/mod.rs LOC delta).

## Risks / open questions

1. **`Docs::spawn` may require additional setup** not covered in the canonical example
   (Downloader, ProtectCallbackHandler). The example in `examples/setup.rs` doesn't pass
   these — `Docs::builder().spawn` handles them internally via `Engine::spawn` defaults.
   If GREEN phase surfaces a missing-arg error, consult `engine.rs::Engine::spawn` signature.

2. **`MemStore::default()` vs explicit `MemStore::new()`**: the example uses `::default()`.
   Internal type is `iroh_blobs::store::mem::MemStore` which itself is an Arc-wrapped
   handle. `.clone()` is cheap (Arc bump). Captured cleanly into `spawn_doc_listener`.

3. **Event loop timing in `send_message_emits_message_received`**: The test sends
   `SendMessage` then awaits `ui_rx.recv()`. The subscribe loop task must wake up,
   consume the `InsertLocal` event, fetch the blob, decode, and send to ui_tx — all
   within the 2s timeout. If timing is flaky, bump to 5s or use `tokio::task::yield_now()`
   to give the listener task a chance to run before the assertion.

4. **`Read-to-bytes` API name**: the actual method on `iroh_blobs::api::Store` /
   `MemStore` may be named differently (e.g., `read_to_bytes`, `get`, `read`). If G4
   fails to compile, look in `iroh-blobs-0.103.0/src/api/blobs.rs` for the read API.

5. **Cleanup of `iroh_data/` between test runs**: if a CI run aborts mid-test, the
   `iroh_data/` directory may linger with locked `.redb` files. Tests should clean up
   in their own `Drop` or use `tempdir` crate (new dep — skip; use std::env::temp_dir
   + AtomicU64 as in storage/db.rs::temp_db_path).

6. **Drop-order between Endpoint and Router**: `_router` is held by assignment in `new`
   and dropped at end of `NetworkManager::new`. The fields `endpoint`, `docs`, `blobs`,
   `gossip` (gone) all need to outlive the Router. Verify: when `_router` drops, the
   protocols (Blobs, Gossip, Docs) are shut down — the fields stored in `Self` are
   clones that can outlive that shutdown (they're independent handles). Should be OK,
   but if Router drop causes issues, may need to attach the Router to `Self` instead.

## Self-review checklist (writing-plans skill)

- **Spec coverage**: design.md §7.1 (Endpoint→ALPN→Docs), §9 Phase 1 step 3 (accept
  iroh_docs::ALPN, hold Docs, Create/Join/Send/subscribe), §11 Debt #2 (persistence) —
  all addressed in Tasks.
- **Placeholder scan**: All steps have actual code. No "TBD" or "implement later".
- **Type consistency**: `NetworkManager::new(ui_tx, ui_rx, storage_path)` matches between
  RED tests, GREEN impl, main.rs call site. `Doc`/`Docs`/`AuthorId`/`DocTicket`/`LiveEvent`
  types used consistently with verified source paths in iroh-docs-0.101.0.
- **Test commands**: `cargo check --tests`, `cargo test`, `cargo build`, `cargo fmt
  --check`, `cargo clippy --all-targets` — all exact commands with expected output.
