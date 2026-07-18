# OpenAmity — Design Reference

> The **living** architecture reference. When this file and `ARCHITECTURE.md` disagree, this file wins.
> `ARCHITECTURE.md` is the frozen v5.1 plan; `design.md` describes what is built today and where
> it is going. Last verified: 2026-07-17.

---

## 0. How to read this file

- **Sections 1–8** describe the system *as it exists today* (verified against `src/`).
- **Section 9** describes the *intended* evolution (roadmap, not commitments).
- **Section 10** records architectural decisions (ADRs).
- **Section 11** is the debt ledger — explicit, dated, owned.

If you change code in a way that violates a section here, update this file **in the same change**.
Readers do not have access to your intent; they only have this document.

---

## 1. System Principles

OpenAmity is a **desktop-only, serverless, P2P Discord-style** communication platform. Its
invariants, in strict priority order:

1. **Privacy is non-negotiable.** No accounts, no servers, no central authority. Identity is
   a BIP39 seed phrase. Content at rest is encrypted; content in transit is E2EE.
2. **Do more with less.** Pure-Rust stack. One embedded DB. One P2P layer. No backend. No
   mobile. No multi-device sync.
3. **Local authority.** Every client is sovereign. Moderation, permissions, and flood control
   are enforced by the *local* client on replicated data — they are policies, not protocol
   guarantees. See §7 and `THREAT_MODEL.md`.
4. **Búnker Rust.** C bindings are a last resort. Audio, crypto, net, storage, UI — all Rust.

What the system **does not** promise (see `THREAT_MODEL.md` for the full list): metadata
resistance, Sybil resistance, cryptographic delete across replicas, defense against a forked
client, or resistance to global passive surveillance.

---

## 2. Module Architecture (DDD)

The crate is organized as DDD-style layers. **Five modules exist today; two are planned and
must not be created speculatively.**

### 2.1 Existing modules

```
src/
├── main.rs              Entry point, thread spawn, Dioxus window + custom head.
├── app.rs               Root component, AppState, Signal<Vec<Message>> context.
├── identity/             BIP39 + Argon2id + Ed25519. SecureRootKey zeroizes on drop.
├── storage/              redb wrapper + XChaCha20-Poly1305 envelope encryption.
├── network/              iroh Endpoint + Router, NetworkMessage enum, mpsc driver.
└── ui/
    ├── screens/          onboarding | profile_setup | main_layout
    └── components/       server_rail, channel_list, chat_area, dm_sidebar,
                         friends_area, modals, context_menu
```

### 2.2 Planned modules (create only when a design needs them)

- **`domain/`** — Pure business logic: roles, permissions, message-filtering rules. Depends
  on nothing external. This is where "is this author allowed to post in this channel?" lives.
- **`audio/`** — `cpal` capture → `sonora` AEC → `opus` encode → stream over QUIC. MVP cap:
  10 concurrent voice participants.

### 2.3 Dependency direction (invariant)

```
ui ──→ storage ──→ identity
ui ──→ network ──→ identity
domain (future) ← identity, storage      (domain depends on nothing external)
audio (future) ──→ network, identity
```

**Hard rule:** `ui` must NEVER import `chacha20poly1305`, `argon2`, or `ed25519-dalek`
directly. Cryptographic operations cross layer boundaries only through `identity` or
`storage` service functions. Reviewing a PR that adds such an import to `ui/` is an automatic
request-changes from Oracle.

---

## 3. Runtime Architecture

### 3.1 Thread model

Two OS threads. No more.

| Thread | Runtime | Owns | Responsibility |
|---|---|---|---|
| Main | Dioxus desktop event loop | `LaunchBuilder`, `AppState`, `Signal<Vec<Message>>` | Render, handle UI events, write to Signals |
| Background | `tokio::runtime::Runtime` (full features) | `NetworkManager` | iroh endpoint, `iroh-docs` sync, mpsc driver loop |

The background thread is spawned in `main.rs:22` via `std::thread::spawn`. The UI thread does
**not** run a Tokio runtime; Dioxus owns its event loop. Cross-thread communication is
exclusively via two `tokio::sync::mpsc` channels (see §3.3) and Dioxus `Signal<T>` writes.

### 3.2 Why this split

Dioxus desktop is NOT async-runtime-friendly on the UI thread — it owns its own event loop
and wry webview. Embedding a competing Tokio runtime there is a footgun. Running the network
on a sibling thread with its own runtime, bridged by mpsc + Signals, is the cleanest split.

### 3.3 Channel wiring

`main.rs:18-19` declares two channels:

```rust
let (ui_tx,   network_rx) = mpsc::channel(100);   // UI → Network
let (network_tx, ui_rx)  = mpsc::channel(100);   // Network → UI
```

| Channel | Sender | Receiver | Lives in |
|---|---|---|---|
| UI → Network | `ui_tx` | `network_rx` | sender leaks in main (unused), receiver moves into `NetworkManager` |
| Network → UI | `network_tx` | `ui_rx` | sender moves into `NetworkManager`, receiver **is dropped** in main scope |

`NetworkMessage` (defined in `network/mod.rs:9-20`) carries both directions:

- **Commands (UI → Network):** `CreateChannel`, `JoinChannel { ticket_str }`,
  `SendMessage { channel_id, content }`.
- **Events (Network → UI):** `ChannelCreated`, `ChannelJoined`,
  `MessageReceived { channel_id, author, content }`, `Error { message }`.

### 3.4 THE wiring gap (Debt #1) — RESOLVED 2026-07-17

**Resolved.** The implementation landed in three files:

- `app.rs` declares `pub static UI_BRIDGE: OnceLock<UiBridge>` holding the UI-side
  channel endpoints (`tx: mpsc::Sender`, `rx_slot: Arc<Mutex<Option<Receiver>>>`).
- `main.rs` populates `UI_BRIDGE` before `LaunchBuilder::launch(App)` runs.
- `App` spawns a `use_resource` drain coroutine that `take()`s the receiver once
  (idempotent: `None` on re-spawn → early return), loops `rx.recv().await`, and writes
  `MessageReceived` events through the pure helper `apply_received_message(state, msg)`
  into the `Signal<Vec<Message>>` context provided at `app.rs:27`.
- `chat_area.rs::send_msg` fires `NetworkMessage::SendMessage { ... }` via
  `bridge.tx.try_send(...)` (best-effort, sync) before the local echo — **Debt #3 resolved**.

Two unit tests in `app.rs` (`apply_received_message_appends_to_state`,
`non_received_messages_are_ignored`) seed Debt #10's `cargo test` wiring.
Oracle verdict (2026-07-17): APPROVED, 10/10 checklist items PASS. See
`DOCS/evidence/notepad-wire-ui-rx-couroutine.md`.

The historical context below is preserved for reference:

---

On the Network → UI side, `ui_rx` is created in `main.rs:19` and **never moved into the Dioxus
context**, so it is dropped when `main` returns control to `LaunchBuilder::launch`. The
`NetworkManager` can keep calling `network_tx.send(MessageReceived{...})` and the messages
land in the channel buffer and are then dropped on the floor when the channel is closed.

**Effect:** received P2P messages cannot reach the UI. This is the #1 functional blocker for
the app — the send path (`SendMessage` from `chat_area.rs`) also does not reach the network
(see Debt #3). The chat is currently a local echo only.

**Intended fix (see §9 Phase 1):**
1. `main.rs` keeps `ui_rx` and hands it to a Dioxus `use_future`/`use_coroutine` running on
   the UI thread that polls `ui_rx.recv()` and writes received messages into the
   `Signal<Vec<Message>>` provided at `app.rs:18`.
2. `chat_area.rs::send_msg` clones the `ui_tx` (from context) and fires
   `NetworkMessage::SendMessage { ... }` before mutating the local Signal.

`use_coroutine` is preferred over `use_future` here because we want one long-lived task whose
single job is draining `ui_rx` for the entire app lifetime, not a per-render retry.

---

## 4. Identity & Security Model

Three cryptographic chains. The diagram below is authoritative for the existing code.

```
                       BIP39 (12 words, 16 bytes entropy, OsRng)
                                  │
                          ┌───────┴────────┐
                          ▼                ▼
                ┌─────────────────┐  ┌──────────────────────┐
                │  SecureRootKey  │  │   PIN (user-chosen)  │
                │  [u8;32]        │  │        │             │
                │  ZeroizeOnDrop  │  │        ▼             │
                └────────┬────────┘  │  Argon2id            │
                         │           │  (static salt — Debt #6)
                         ▼           │        │             │
                ┌─────────────────┐  │        ▼             │
                │  Ed25519 Device │  │  [u8;32] key          │
                │  SigningKey     │  │  (encryption key)     │
                │  (signs msgs)   │  └────────┬─────────────┘
                └─────────────────┘           │
                                              ▼
                                  ┌────────────────────────┐
                                  │ XChaCha20-Poly1305      │
                                  │ nonce = 24B OsRng       │
                                  │   per-encryption random │
                                  │ plaintext = seed phrase │
                                  └────────────┬───────────┘
                                               ▼
                                  ┌────────────────────────┐
                                  │ redb IDENTITY_TABLE     │
                                  │ key="encrypted_seed"   │
                                  │ value=nonce‖ciphertext  │
                                  └────────────────────────┘
```

### 4.1 Identity chain (BIP39 → Root → Device)

- **Entropy:** 16 bytes from `OsRng` (`identity/keys.rs:14`). ⇒ 12-word English mnemonic.
- **Root key:** `derive_root_key` (`keys.rs:30`) parses the mnemonic, calls
  `Mnemonic::to_seed("")` (empty passphrase), and takes the first 32 bytes as
  `SecureRootKey { bytes }`. The key `Zeroize`s on drop.
- **Device key:** `generate_device_key` (`keys.rs:59`) draws 32 bytes from `OsRng` and
  constructs an `ed25519_dalek::SigningKey`. This is the per-installation signing identity.

> ⚠ **Known drift:** `ed25519-dalek` is pinned via `version = "*"` in `Cargo.toml:28`. The
> manual `OsRng.fill_bytes` + `SigningKey::from_bytes` pattern dodges a feature-flag mismatch
> with `rand_core` across versions. Do NOT "modernize" this to `SigningKey::generate(&mut OsRng)`
> without first pinning `ed25519-dalek` to a concrete minor and verifying the `rand_core`
> feature compiles. See ADR-0003.

### 4.2 At-rest encryption (PIN → Argon2id → XChaCha20 → redb)

- The user supplies a short PIN during onboarding. `derive_encryption_key(pin)`
  (`identity/keys.rs:47`) runs Argon2id with default params and a **static salt**
  `b"OpenAmityLocalSalt123"` to produce a 32-byte key.
- `storage::Storage::save_encrypted_seed` (`storage/db.rs:29`):
  - Generates a fresh 24-byte `XNonce` from `OsRng`.
  - Encrypts the seed phrase UTF-8 bytes with `XChaCha20Poly1305`.
  - Stores `nonce ‖ ciphertext` as a single `&[u8]` value under key `"encrypted_seed"` in the
    redb `IDENTITY_TABLE`.
- `load_decrypted_seed` (`storage/db.rs:55`) reverses: splits at 24 bytes, reconstructs the
  cipher, attempts decrypt. A wrong PIN ⇒ AEAD tag mismatch ⇒ `Err("PIN incorrecto o datos
  corruptos")`.
- XChaCha20-Poly1305 is chosen (not ChaCha20-Poly1305) because the 24-byte nonce permits
  random nonces without collision-risk accounting on a single key.

### 4.3 In-transit

QUIC is provided by iroh's `Endpoint` (`network/mod.rs:36`). Application-layer E2EE is the
design intent but **is not yet implemented** — `iroh-docs` provides the replication substrate,
additional envelope crypto on replicated payloads is a Phase 2 concern. For current threat
coverage see `THREAT_MODEL.md`.

### 4.4 Memory hygiene

- `SecureRootKey` derives `Zeroize` + `ZeroizeOnDrop` (`identity/keys.rs:8`).
- The Argon2 output ([u8;32]) and the seed-phrase `String` in `save_encrypted_seed` are NOT
  yet zeroized — see Debt #6 / ADR-0002.
- The `zeroize-audit` skill (Trail of Bits) is installed. Run it after any edit to
  `identity/` or `storage/`.

---

## 5. Data Model

### 5.1 Local DB (redb, `openamity.redb` at project root)

One file, single-writer. Today there is a single table.

| Table | Key | Value | Lifecycle |
|---|---|---|---|
| `IDENTITY_TABLE` (`"identity"`) | `&str` | `&[u8]` | row `"encrypted_seed"` = nonce‖ciphertext |

**Missing tables** (debt; do not add speculatively — add with a design note):
- `profiles` — display_name, username, avatar blob ref. (See Debt #4.)
- `servers` — server id, name, owner, join ticket.
- `channels` — channel id, server id, name, type (text/voice).
- `messages` — message id, channel id, author DeviceKey, timestamp, ciphertext.

The current in-memory `NetworkManager` (`iroh Node::memory()` is *not* actually used —
`Endpoint::builder(presets::N0).bind()` produces a disk-backed endpoint, see Debt #2) means
P2P state does not survive restart. Only `encrypted_seed` does. This contradicts
ARCHITECTURE.md §5 ("channels are replicated documents") — that is the target, not the present.

### 5.2 Replicated documents (iroh-docs, planned)

Each concern maps to one `iroh-docs` append-only namespace (design intent):

| Namespace | Key | Value | Notes |
|---|---|---|---|
| `channel:<id>` | monotonic seq | signed message envelope | append-only chat log |
| `server:<id>:config` | field path | JSON-ish blob | roles, permissions, name |
| `server:<id>:presence` | NodeId | online/away/offline + ttl | ephemeral; tombstoned |
| `server:<id>:bans` | banned NodeId | ban record + signer | append-only; clients drop matching msgs |

The current `NetworkMessage` enum already models the UI surface of this model:
`CreateChannel` / `JoinChannel { ticket_str }` / `SendMessage { channel_id, content }` /
`MessageReceived { channel_id, author, content }`. The `iroh-docs` plumbing behind these is
stubbed (`network/mod.rs:71, 84, 95` all carry `// TODO`).

---

## 6. UI Architecture (Dioxus + DaisyUI)

### 6.1 State machine

`app.rs:8-12` declares the root state:

```rust
pub enum AppState { Onboarding, ProfileSetup, MainApp }
```

`App` (app.rs:15) holds a `Signal<AppState>` initialized to `Onboarding` and provides a
`Signal<Vec<Message>>` via `use_context_provider` (`app.rs:18`). The chat-area component
consumes that context (`ui/components/chat_area.rs:16`). Transitions are driven by passing
the `state` Signal as a prop into each screen, which writes the next state.

```
Onboarding ──(seed saved + PIN verified)──→ ProfileSetup
ProfileSetup ──(name + username entered)──→ MainApp
                                         │
                                         ▼
                   (no persistence — Debt #4)
```

### 6.2 Component tree

```
App
├── Onboarding        6 steps: generate/enter seed → PIN → verify → save
├── ProfileSetup      form: display_name + username   (UI-only, no persist)
└── MainApp
    ├── ServerRail       hardcoded ["Rust","Gaming","OpenAmity"]
    ├── (sidebar/chat routing)
    │   ├── ChannelList  hardcoded ["general","desarrollo","sala-reuniones"]
    │   ├── ChatArea     consumes Signal<Vec<Message>>  ★ the only live state
    │   ├── DmSidebar
    │   ├── FriendsArea
    │   ├── CreateServer (modal)
    │   ├── UserSettings (modal)
    │   └── ContextMenu  (MenuType + ContextMenuState)
```

★ `ChatArea` is the single component that both reads and writes the global
`Signal<Vec<Message>>`. Its `send_msg` only mutates the Signal locally today (Debt #3).

### 6.3 Styling & window

- Tailwind 4 + DaisyUI 5 are loaded from CDN in `main.rs:37-46` via `with_custom_head`. No
  postcss config, no build step — runtime JIT in the webview.
- Discord palette: `#1E1F22` rail, `#2B2D31` sidebar, `#313338` chat. Use the
  `daisyui-colors` skill; do not introduce new hex tokens without a design note.
- Window: 900×700 logical, title `"OpenAmity - Privacidad Extrema"`.

---

## 7. P2P & CRDT Sync (Capa `network`)

### 7.1 Currently built

`NetworkManager::new` (`network/mod.rs:62-66`) takes `(ui_tx, ui_rx, storage_path: Option<PathBuf>)`
and:
- Builds an `iroh::Endpoint` via `Endpoint::builder(presets::N0).bind().await?` (n0 discovery +
  relay). Endpoint state is per-process (NodeId rotates per launch — D9 design choice; threat
  model doesn't require stable NodeId).
- Builds `iroh_blobs::store::mem::MemStore::default()` (in-memory blob store — even in
  persistent mode, content bytes are process-local; only replica entries persist).
- Spawns `iroh_gossip::net::Gossip::builder().spawn(endpoint.clone())`.
- Constructs `iroh_docs::protocol::Docs` via `Docs::memory()` for tests or
  `Docs::persistent(dir)` for prod (where `dir = "iroh_data"`); calls
  `.spawn(endpoint, blobs, gossip).await?` to wire the sync engine.
- Spawns `Router::builder(endpoint)` with `.accept(BLOBS_ALPN, ...).accept(GOSSIP_ALPN, gossip)
  .accept(DOCS_ALPN, docs.clone()).spawn()` — iroh-docs canonical wire pattern from
  `iroh-docs-0.101.0/examples/setup.rs`.
- Resolves `docs.author_default().await?` — created on first start (hex-encoded in
  `iroh_data/default-author` for persistent mode), reloaded on restart.

`NetworkManager::run` (`network/mod.rs:108`) is a `tokio::select!` loop that only handles
`ui_rx.recv()`. `handle_ui_message` (`network/mod.rs:117`) implements:
- `CreateChannel`: `docs.create()` → `doc.share(ShareMode::Write, ...)` → emit `ChannelCreated`
  with parseable ticket_str; `doc.subscribe().await?` + `doc.start_sync(vec![]).await?`
  (bootstraps the live actor so `InsertLocal` events fire on local writes); spawn listener
  task consuming the subscribe stream.
- `JoinChannel`: `DocTicket::from_str` → `docs.import(ticket)` → `doc.subscribe()` +
  `start_sync(vec![])` for parity with CreateChannel; emit `ChannelJoined`.
- `SendMessage`: `doc.set_bytes(author_id, key, value)` where `key = "msg:{ts_ns:020}"` and
  `value = content.into_bytes()` (envelope simplified from D5 — author info is fetched from
  `entry.author()` on the receive side, no in-envelope encoding needed for MVP).

`spawn_doc_listener` (`network/mod.rs:175-206`) consumes the `impl Stream<Item=Result<LiveEvent>>`
that `subscribe()` returned; on `InsertLocal`/`InsertRemote` events it calls
`decode_entry(blobs, entry, channel_id)` which fetches the value bytes via
`blobs.blobs().get_bytes(hash).await?`, derives the author string from `entry.author().to_string()`,
and emits `MessageReceived { channel_id, author, content }` to `ui_tx`. Missing blobs and
non-UTF-8 gracefully return `None` (silent skip — MVP limitation, see Debt #17 for the
encryption-at-rest gap that compounds the data-loss risk on device theft).

### 7.2 Target model

- A channel == an `iroh-docs` document (namespace). Joining a channel == importing a
  `DocTicket`. Each document is append-only; entries are key=value where key encodes a
  monotonic sequence and value is the message content bytes (MVP). Phase 3 will wrap the
  value in a signed envelope using `identity::DeviceKey` (Ed25519) — see `design.md` §4
  Threat model "Application-layer E2EE is the design intent but is not yet implemented".
- Moderation is **application-layer, best-effort**. Anyone can `set_bytes` on a document
  (CRDT semantics). The local client filters entries whose author is banned on that server
  or lacks the role for the channel. Filtered entries are deleted locally ("best effort") —
  they may already have been replicated to other honest clients, which will also filter.
- `iroh-blobs` is reserved for file/media transfer (avatars, attachments). Declared, unused
  except as the in-memory backing store for `iroh-docs` entry values (per the canonical
  wiring — Docs::spawn requires a blobs store).

### 7.3 What "no backend" means here

iroh provides a relay/discovery network (NAT traversal + relayed connectivity bootstrapping),
**not** a storage backend. No persistent server holds channel state. Two online peers with a
`DocTicket` sync directly or via relay; an offline peer's writes propagate when it next comes
online and syncs the document with any peer that has the newer state.

`THREAT_MODEL.md` captures the implication: a relay operator learns *who talks to whom and
when* (metadata) but not *what*.

---

## 8. Build, Run, Verify

### 8.1 Build

```bash
cargo build                                  # debug build
cargo run                                    # launch the desktop window
cargo clippy --all-targets -- -D warnings    # zero warnings (compiler-enforced)
cargo fmt --check                            # formatting gate
cargo test                                   # today: zero tests (Debt #10)
```

### 8.2 Profiles

`Cargo.toml` defines:
- `[profile.dev.package."*"]`: `opt-level = 1` — dependencies compile fast-but-not-glacial.
- `[profile.dev]`: `debug = 0` + `split-debuginfo = "unpacked"` — fast link on Windows.

`.cargo/config.toml` configures `mold`/`lld`/`clang` linkers per target triple for fast
incremental links.

### 8.3 Runtime requirements

- Desktop only. Tested mentally on Windows; Linux/macOS targets compile but are not QA'd.
- Network egress to iroh N0 relays (for NAT traversal) is required for actual P2P. Today
  (in-memory stub) the app runs fine offline — the network layer does nothing observable.

---

## 9. Roadmap

This is a direction, not a commitment. Each phase should be entered via a
`DOCS/plans/<slug>.md` written under the PIN phase of LOOP-PROTOCOL.

### Phase 1 — Wire the chat loop (functional MVP)

Goal: a user can exchange text messages with another peer.

1. **Debt #1** — move `ui_rx` into a Dioxus `use_coroutine` on the UI thread that writes
   received messages into `Signal<Vec<Message>>`.
2. **Debt #3** — `chat_area.rs::send_msg` fires `NetworkMessage::SendMessage { ... }` into
   `ui_tx` (cloned from context) before/after the local echo.
3. **Debt #2** — accept `iroh_docs::ALPN` on the `Router`, hold a real `Docs` handle in
   `NetworkManager`. Implement `CreateChannel` / `JoinChannel` / `SendMessage` against real
   `Doc::set_bytes`. Implement `spawn_doc_listener` to subscribe and forward events via `ui_tx`.
4. **Debt #4** — add a `profiles` table; persist display_name + username from
   `profile_setup.rs`.

Exit criteria: two OpenAmity instances on two machines exchange visible text messages,
survive a restart of the sender (receiver still has the history replicated).

### Phase 2 — Persistence & hardening

1. Persist `iroh-docs` state to disk (replace the in-memory author + use `iroh`
   persistent stores). Surfaces current `cargo` warnings on `Node::memory` if any.
2. **Debt #6** — per-install random 16-byte Argon2id salt, stored next to
   `encrypted_seed`. Migration path for existing installs: re-derive on next unlock.
3. `domain/` module: roles, permissions, ban-list evaluation. Pure logic, unit-tested.
4. **Debt #5** — `servers` / `channels` redb tables; replace hardcoded ServerRail /
   ChannelList data.
5. **Debt #10** — establish `tests/` convention and wire the first integration test
   (identity round-trip: generate → derive → save → load).

### Phase 3 — Resilience & UX

1. **Debt #7** — `Runtime::new().unwrap()` → graceful user-visible error with retry.
2. Voice channel prototype (`audio/`): cpal capture → opus → QUIC stream. 10-person cap.
3. `iroh-blobs` for attachments & avatars.
4. i18n via `fluent` (currently declared, unused; UI is hardcoded Spanish).
5. System tray via `tray-icon` (declared, unused).

### Phase 4 — Maturity

1. Dependency pinning: tighten every `version = "*"` in `Cargo.toml` to a concrete minor.
   Specifically `ed25519-dalek` before any change to `keys.rs:59` (see ADR-0003).
2. Audit-ready crypto: full Argon2id params tuning (m/t/p), per-install salt, zeroize on all
   intermediate key material.
3. Remove unused deps (`iroh-blobs`, `cpal`, `opus`, `sonora`, `rubato`, `image`,
   `tray-icon`, `fluent`, `intl-memoizer`) — or wire them. See Debt #9.
4. Docs cleanup: remove `planner/` orphan agent dir (Debt #11), reconcile README +
   ARCHITECTURE with this file (Debt #12).

---

## 10. ADRs (Architectural Decision Records)

> Format: Context → Decision → Consequences. Numbered, immutable once merged; supersede by
> writing a new ADR that points at the old one.

### ADR-0001 — Desktop-only, no multi-device sync

- **Context:** Competitive pressure to support mobile + multi-device. Each adds a surface
  area for key leaks (key sharing between devices is the hard problem).
- **Decision:** Desktop only for the MVP and foreseeable future. Identity lives on one
  machine. No key-sync protocol.
- **Consequences:** UX is "your identity is this machine". Lost machine = lost identity
  (recover via seed-phrase backup). Removes a class of crypto risk. Closes a UX feature.

### ADR-0002 — Static Argon2id salt (currently)

- **Context:** PIN → 32-byte KDF output via Argon2id. Need a salt.
- **Decision:** `b"OpenAmityLocalSalt123"` (hardcoded) exists today. Acceptable only because
  the DB is local and the threat model does not yet assume stolen-DB attacks; see
  `THREAT_MODEL.md` row "Dispositivo robado".
- **Consequences:** Enables rainbow precomputation against common PINs across installs.
  Tracked as Debt #6 — fix before any claim of "production-ready" security. Supersession
  plan: ADR-0002a (random per-install salt, to be written when implemented).

### ADR-0003 — ed25519-dalek pinning and the manual OsRng fill

- **Context:** `ed25519-dalek` API drifts across minor versions w.r.t. `rand_core` features.
  The crate is currently declared `version = "*"` in `Cargo.toml:28`.
- **Decision:** Generate 32 bytes from `OsRng` manually and call `SigningKey::from_bytes`.
  This avoids touching the `rand_core` feature flag at all.
- **Consequences:** Marginally less idiomatic. Safe as long as `OsRng` remains the system CSPRNG.
  `ed25519-dalek` MUST be pinned to a concrete minor before any "modernization" attempt;
  otherwise a build break or a silent feature mismatch is likely.

### ADR-0004 — Two threads, mpsc bridge, Signals for UI reactivity

- **Context:** Dioxus desktop owns its event loop; a competing Tokio runtime on the UI
  thread is a footgun.
- **Decision:** Two OS threads. Tokio runtime on a sibling thread. Cross-thread via
  `tokio::sync::mpsc` channels + `Signal<T>` writes from outside `rsx!`.
- **Consequences:** No `tokio::spawn` on UI thread; async UI work uses Dioxus
  `use_coroutine` / `use_future`. Clean separation; small ceremony for the bridge. **Debt #1
  is the unfinished half of this decision.**

### ADR-0005 — Moderation is application-layer, best-effort

- **Context:** `iroh-docs` is an open-write CRDT. Banning/role enforcement cannot be enforced
  at the protocol level.
- **Decision:** Each client filters replicated entries against its local view of server
  policy. Banned-author entries are visually hidden and locally pruned.
- **Consequences:** A banned user can still *write* to the document and other honest clients
  will receive the bytes (bandwidth/conv) but will discard them. There is no global delete.
  See `THREAT_MODEL.md` "Contención de flood a nivel de almacenamiento".

---

## 11. Debt Ledger

Each item: id • symptom • where • fix • owner-status. Ordered by functional impact.

| # | Symptom | Where | Fix | Status |
|---|---|---|---|---|
| 1 | `ui_rx` has no consumer; received messages drop | `main.rs:19`, `network/mod.rs:56` | drain via `use_coroutine` on UI thread, write to `Signal<Vec<Message>>` | **resolved 2026-07-17** (drained via `use_resource` in `app.rs` + `UI_BRIDGE` OnceLock singleton) |
| 2 | NetworkManager in-memory only; state lost on restart | `network/mod.rs:62` | accept `iroh_docs::ALPN`, hold `Docs` handle, persistent iroh stores | **resolved 2026-07-17** (Docs::memory/persistent wired, ALPN accept for BLOBS/GOSSIP/DOCS, real `docs.create`/`import`/`set_bytes`/`subscribe`/`share`, `author_default`, `start_sync` bootstraps live actor + `InsertLocal` events; `iroh_data/` directory persists `docs.redb` + `default-author` across binary restart (binary launches verified SURFACE phase); 3 new async tests + 8/8 cargo test pass in 0.30s; Oracle APPROVED 12/12 checklist items PASS, 0 blocking findings; iroh-gossip direct dep `0.101` added, iroh family pins tightened `1.0`/`0.101`/`0.103` — partial close of Debt #14; main.rs threads `Some(PathBuf::from("iroh_data"))` to NetworkManager::new) |
| 3 | `send_msg` only mutates local Signal; never reaches network | `ui/components/chat_area.rs` | clone `ui_tx` from context, fire `SendMessage{...}` | **resolved 2026-07-17** (`chat_area.rs::send_msg` fires `bridge.tx.try_send(SendMessage{...})` before local echo) |
| 4 | Profile setup does not persist | `ui/screens/profile_setup.rs` | add `profiles` table, write on transition | **resolved 2026-07-17** (added `PROFILES_TABLE` + `Profile` struct with manual length-prefix binary ser/de + `save_profile`/`load_profile` XChaCha20-Poly1305 envelope in `storage/db.rs`; `SessionKey` Zeroize wrapper in `identity/keys.rs`; `STORAGE: OnceLock<Arc<Storage>>` + `SESSION_KEY: OnceLock<SessionKey>` in `app.rs` mirroring `UI_BRIDGE` precedent; onboarding populates OnceLocks after seed save; ProfileSetup writes profile before transitioning to MainApp; 3 unit tests pass; Oracle APPROVED) |
| 5 | ServerRail + ChannelList hardcoded | `ui/components/server_rail.rs`, `channel_list.rs` | `servers` + `channels` redb tables, UI reads from Signal | open, Phase 2 |
| 6 | Static Argon2id salt | `identity/keys.rs:52` | random 16-byte salt per install, stored next to `encrypted_seed`; migrate on next unlock | open, Phase 2 — see ADR-0002 |
| 7 | `Runtime::new().unwrap()` panic-on-failure | `main.rs:23` | graceful error with user-visible retry | open, Phase 3 |
| 8 | `domain` + `audio` modules referenced but absent | docs only | create modules when designs need them; do not propagate the phantom in new docs | open — partly addressed by this file |
| 9 | Unused deps: `iroh-blobs`, `cpal`, `opus`, `sonora`, `rubato`, `image`, `tray-icon`, `fluent`, `intl-memoizer` | `Cargo.toml` | wire-or-remove in Phase 3 | open |
| 10 | No git repo, no tests | repo root | first test establishes `tests/` + `cargo test` wiring; Hephaestus rule: don't add tests to a codebase with none | **partially resolved 2026-07-17** — first `#[cfg(test)]` block + 2 unit tests land in `app.rs` (cargo test passes); `tests/` integration-test dir convention deferred (bin crate — needs `src/lib.rs` split before adding integration tests) |
| 11 | `planner/` orphan agent dir | `.agents/agents/planner/` | delete once backup confirmed | open — low priority |
| 12 | Stale docs (cosmetic drift) | README (egui), THREAT_MODEL + SECURITY (OpenSpeaking titles), ARCHITECTURE §3 (phantom modules), Cargo.toml:56 (egui comment) | correct in-place | **resolved 2026-07-17** (remaining: `DOCS/plans/` + `DOCS/evidence/` dirs missing — create before first use) |
| 13 | 4× `unwrap()` call sites across the codebase | `main.rs:23`, `identity/keys.rs:19`, `ui/components/server_rail.rs:56`, `ui/components/modals.rs` | replace with `?`-friendly error return or graceful fallback | open |
| 14 | `Cargo.toml` uses `version = "*"` for 13 deps | `Cargo.toml` | pin to concrete minors before adding new code that depends on them | open — see §2 hygiene rule |
| 15 | No unlock screen on app restart | `main.rs`, `app.rs::App` | app always starts at `Onboarding` even when `encrypted_seed` exists; user must re-do onboarding to re-derive key. Add a PIN-unlock screen at startup: open `Storage::new`, prompt for PIN, `derive_encryption_key(pin)`, attempt `load_decrypted_seed` to validate, populate `SESSION_KEY` + `STORAGE`, transition to `MainApp` directly. Deferred from Debt #4 work (profile_setup persistence; the unlock flow is the natural sibling) | open, Phase 1–2 |
| 16 | (not logged — Oracle review of Debt #2 GREEN confirmed `network/mod.rs` production code is ~200 non-blank LOC, under §5's ">250 pure LOC is an architectural defect" threshold — file-split deferral was premature) | — | — | not-applicable — re-evaluate when the file grows past 250 LOC |
| 17 | `iroh_data/docs.redb` + `default-author` unencrypted at rest | `network/mod.rs::new` (Docs::persistent), `iroh_data/*` directory | apply XChaCha20-Poly1305 envelope to docs.redb or use iroh-docs native encryption if supported; also encrypt `default-author` (hex of author public key is fine to leak; the secret key for authors lives in docs.redb and IS sensitive). Blast radius on device theft: author secret-key compromise → impersonation on existing channels (NOT BIP39-seed compromise which stays PIN-encrypted via `encrypted_seed` envelope). Noted by Oracle as a gap in Debt #2 GREEN review | open, Phase 4 |

---

## 12. File Reference

```
AGENTS.md                agent-facing rules (read first; this file second)
design.md                this file — living architecture reference
ARCHITECTURE.md          frozen v5.1 plan (Spanish; may drift from reality)
THREAT_MODEL.md          adversary model + explicit limits (Spanish)
SECURITY.md              vuln disclosure policy (Spanish)
README.md                project introduction (Spanish)
DOCS/LOOP-PROTOCOL.md    PIN-RED-GREEN-SURFACE-CLEAN workflow
Cargo.toml               deps + profiles
.cargo/config.toml       linker config per target triple
src/                     ~1,693 LOC across 20 Rust files
openamity.redb           embedded database (binary; gitignore when repo exists)
```

When in doubt, the source is truth. This file is the map; `src/` is the territory.
