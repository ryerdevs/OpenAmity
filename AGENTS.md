# OpenAmity — Agent Context

> Single source of truth for any AI agent (human or LLM) contributing to this repository.
> Read this file **before** touching code. If reality drifts from this file, fix this file first.

---

## 1. Project Identity

**OpenAmity** is a pure-Rust, serverless, P2P Discord-style communication platform built on
the *"do more with less"* philosophy with **extreme privacy** as a non-negotiable invariant.

- **Platform target:** Desktop only — Windows, Linux, macOS. No mobile. No multi-device sync.
- **No backend:** No accounts, no servers, no central authority. Identity is a BIP39 seed phrase.
- **Rust Búnker:** The entire stack is Rust. C bindings are a last resort, never a default.
- **Formerly `OpenSpeaking`:** Renamed to `OpenAmity`. Some legacy artifacts (build dirs, doc
  titles) may still reference the old name — treat them as stale.

---

## 2. Tech Stack

| Layer | Crate | Notes |
|---|---|---|
| GUI | `dioxus` (desktop feature) | Retained-mode, `rsx!` macro. NOT egui (despite stale README comments). |
| Styling | Tailwind 4 + DaisyUI 5 | Loaded from CDN in `main.rs` `with_custom_head`. Discord palette. |
| P2P / CRDTs | `iroh`, `iroh-docs` | `iroh-docs` for append-only replicated documents (channels, presence). |
| Blobs | `iroh-blobs` (declared, unused) | Reserved for file/media transfer. |
| Local DB | `redb` | Embedded, single-file. `openamity.redb` at project root. |
| Crypto at rest | `chacha20poly1305` | XChaCha20-Poly1305 (24-byte nonce). |
| KDF | `argon2` | Argon2id for PIN → encryption key. **Static salt is a known smell — see design.md §Security.** |
| Asymmetric | `ed25519-dalek` | Device keys for message signing. |
| Memory hygiene | `zeroize` | `Zeroize` + `ZeroizeOnDrop` on all secret material. |
| Audio | `cpal`, `opus`, `sonora`, `rubato` | All declared, all unused. Pipeline stubbed. |
| Async | `tokio` (full features) | UI thread + network thread split via `std::thread`. |
| Channels | `tokio::sync::mpsc` | `ui_tx`/`ui_rx` and `network_tx`/`network_rx` in `main.rs`. |
| Tracing | `tracing` + `env_logger` | |
| i18n | `fluent`, `intl-memoizer` | Declared, unused. UI is hardcoded Spanish. |
| Thumbnails | `image` | Declared, unused. |
| System tray | `tray-icon` 0.14 | Declared, unused. |

**Dependency hygiene rule:** `Cargo.toml` currently uses `version = "*"` for 13 crates. This is
**forbidden** for new dependencies and must be tightened incrementally for existing ones. Pin
to a concrete minor version (e.g. `"0.5"`) before adding new code that depends on them.

---

## 3. Architecture (DDD layers)

The crate is split into six modules. **Only five exist today; `domain` and `audio` are planned
but not yet created.** Do not write to `domain` or `audio` without creating the module first.

```
src/
├── main.rs              Entry point. Spawns Tokio runtime in a background thread, wires
│                        mpsc channels, configures the Dioxus desktop window + custom head.
├── app.rs               Root Dioxus component. Owns AppState (Onboarding | ProfileSetup | MainApp)
│                        and provides the Signal<Vec<Message>> context (the chat state).
├── identity/
│   ├── mod.rs           Re-export.
│   └── keys.rs          BIP39, Argon2id, Ed25519. SecureRootKey zeroizes on drop.
├── storage/
│   ├── mod.rs           Re-export.
│   └── db.rs            redb wrapper + XChaCha20-Poly1305 envelope encryption.
├── network/
│   └── mod.rs           NetworkManager (iroh in-memory node, iroh-docs channels, mpsc driver).
└── ui/
    ├── mod.rs           Module pivot.
    ├── screens/         onboarding.rs (6-step wizard), profile_setup.rs (UI only, no persist),
    │                    main_layout.rs (ServerRail + sidebar/chat routing, ContextMenuState).
    └── components/      server_rail, channel_list, chat_area (consumes Signal<Vec<Message>>),
                         dm_sidebar, friends_area, modals (CreateServer/UserSettings),
                         context_menu (full MenuType + ContextMenuState system).
```

**Planned modules (do not create speculatively — wait for the design that needs them):**
- `domain/` — Pure business logic: roles, permissions, message filtering rules. No deps.
- `audio/` — `cpal` capture, `sonora` AEC, `opus` encode, stream over QUIC. 10-person MVP cap.

### Module dependency direction (must hold)

```
ui → storage → identity
ui → network → identity
domain (future) ← identity, storage  (domain depends on nothing external)
audio (future) → network, identity
```

`ui` must NEVER import `chacha20poly1305`, `argon2`, or `ed25519-dalek` directly. Cryptographic
operations cross layer boundaries only through `identity` or `storage` service functions.

---

## 4. Current State (verified 2026-07-17)

### Implemented and working

| Component | File:Line | Status |
|---|---|---|
| 6-step onboarding wizard (BIP39 → Argon2id → redb) | `ui/screens/onboarding.rs` | Functional, persists `encrypted_seed` |
| Root Dioxus component + `AppState` enum | `app.rs:8-15` | Wired |
| `Signal<Vec<Message>>` global chat state | `app.rs:18` | **Integrated** (consumed in `chat_area.rs:16`) |
| ServerRail + ChannelList + ChatArea layout | `ui/screens/main_layout.rs`, components | Visual only, hardcoded data |
| DmSidebar + FriendsArea + modals + context_menu | `ui/components/` | Visual only |
| `SecureRootKey` with `ZeroizeOnDrop` | `identity/keys.rs:5-10` | Cryptographically sound |
| Encrypted seed in redb (XChaCha20-Poly1305, random 24-byte nonce) | `storage/db.rs` | Functional |
| `NetworkManager` (iroh in-memory node, `iroh-docs` namespaces) | `network/mod.rs` | **Half-wired — see gap below** |

### Known gaps (bugs / not-yet-wired)

1. **`ui_rx` channel has no consumer.** ~~`main.rs` creates `mpsc::channel(100)` and passes
   `network_tx` + `network_rx` into `NetworkManager`, but the returned `ui_tx` / `ui_rx` are
   dropped on the floor. `NetworkMessage::MessageReceived` events are produced but never reach
   the UI. **This is the #1 functional blocker** — the app cannot display received messages.~~
   **RESOLVED 2026-07-17.** `UI_BRIDGE: OnceLock<UiBridge>` in `app.rs` now holds the UI-side
   endpoints; `App` drains `ui_rx` via `use_resource` and writes `MessageReceived` into
   `Signal<Vec<Message>>`. See `design.md` §3.4.

2. **`NetworkManager` is in-memory only.** ~~`Node::memory()` state is lost on restart,
   contradicting the design ("channels are replicated documents"). redb persists only the
   seed. Persisting `iroh-docs` state to disk is a Phase 2 goal.~~
   **RESOLVED 2026-07-17.** `Docs::memory()` for tests / `Docs::persistent("iroh_data")` for
   prod wired. `Router` accepts `BLOBS_ALPN` + `GOSSIP_ALPN` + `DOCS_ALPN`. Real
   `docs.create`/`import`/`set_bytes`/`subscribe`/`share`/`start_sync`. Default author
   persisted via `author_default()` (`iroh_data/docs.redb` + `iroh_data/default-author` survive
   binary restart). 3 async tests added; 8/8 cargo test pass. `iroh-gossip` direct dep `"0.101"`
   added; iroh family pins tightened to `"1.0"`/`"0.101"`/`"0.103"` (partial Debt #14 close).
   Oracle APPROVED 12/12 checklist items. See `design.md` §7.1 + §11 Debt #2 (also: Debt #17
   opened — `docs.redb` and `default-author` unencrypted at rest, deferred to Phase 4).

3. **`chat_area.rs` `send_msg` only mutates the local Signal.** ~~It never sends a
   `NetworkMessage::SendMessage` into `network_tx`. The Send path is half-wired.~~
   **RESOLVED 2026-07-17.** `send_msg` now fires `bridge.tx.try_send(SendMessage{...})` before
   the local echo. See `design.md` §3.4.

4. **Profile setup does not persist.** ~~`profile_setup.rs` (91 LOC) collects display_name +
   username, then transitions to `MainApp` without writing them anywhere. No table for
   profiles exists in `storage/db.rs`.~~
   **RESOLVED 2026-07-17.** `Profile` struct + `PROFILES_TABLE` + `save_profile`/`load_profile`
   (XChaCha20-Poly1305 envelope) added in `storage/db.rs`. `SessionKey` (Zeroize+ZeroizeOnDrop)
   in `identity/keys.rs`. `STORAGE: OnceLock<Arc<Storage>>` + `SESSION_KEY: OnceLock<SessionKey>`
   in `app.rs` mirroring `UI_BRIDGE`. Onboarding populates OnceLocks after seed save; ProfileSetup
   writes profile before transitioning to MainApp. See `design.md` §11 Debt #4.

5. **`server_rail.rs` / `channel_list.rs` data is hardcoded.** `ServerRail` ships a literal
   `vec!["Rust", "Gaming", "OpenAmity"]`; `ChannelList` ships `["general", "desarrollo",
   "sala-reuniones"]`. No server/channel tables exist in redb.

6. **Static Argon2id salt.** `identity/keys.rs:52` uses `b"OpenAmityLocalSalt123"`. The inner
   comment justifies it ("redb is local and isolated") but the threat model includes "device
   stolen with weak PIN" — a static salt enables precomputation rainbow tables against common
   PINs. Fix: random 16-byte salt per install, stored next to `encrypted_seed`. See design.md §Security.

7. **`Runtime::new().unwrap()` in main.rs:23.** Panic-on-failure anti-pattern; should bail
   gracefully with a user-visible error.

8. **`domain` and `audio` modules referenced in docs but absent in code.** Do not propagate
   this gap — when writing code that needs them, create the module first.

9. **`iroh-blobs`, `cpal`, `opus`, `sonora`, `rubato`, `image`, `tray-icon`, `fluent`,
   `intl-memoizer` dependencies are unused.** Declared in `Cargo.toml` but never imported.

10. **No git repo, no tests.** `Is directory a git repo: no`. Zero `#[cfg(test)]` blocks. The
    Hephaestus agent rule says *"do not add tests to a codebase with no tests"* — when you
    create the first test, also add `cargo test` wiring and a `tests/` directory convention.

11. **`planner/` agent dir (`.agents/agents/planner/agent.md`) duplicates `prometheus/`.** Orphan.
    Safe to remove once backup is confirmed.

12. **Stale docs (largely resolved 2026-07-17):** Cosmetic drift corrected in README.md
    (egui → Dioxus), THREAT_MODEL.md + SECURITY.md (OpenSpeaking → OpenAmity), ARCHITECTURE.md
    (domain + audio marked as planned, banner pointing to `design.md` as authoritative),
    `Cargo.toml:56` comment (egui → Dioxus). **Still open:** `DOCS/LOOP-PROTOCOL.md` references
    `DOCS/plans/` and `DOCS/evidence/` directories that do not exist — create them before first
    use, do not invent alternative paths.

### File inventory (Rust only)

| File | LOC | Role |
|---|---|---|
| `main.rs` | 49 | Entry, threading, window |
| `app.rs` | 27 | Root component, AppState, Signal context |
| `identity/mod.rs` | 1 | Re-export |
| `identity/keys.rs` | 66 | Crypto identity |
| `storage/mod.rs` | 1 | Re-export |
| `storage/db.rs` | 76 | redb + encryption envelope |
| `network/mod.rs` | 129 | iroh P2P manager |
| `ui/mod.rs` | 2 | Module pivot |
| `ui/screens/mod.rs` | 3 | Module pivot |
| `ui/screens/onboarding.rs` | 326 | Onboarding wizard |
| `ui/screens/profile_setup.rs` | 91 | Profile form (no persistence) |
| `ui/screens/main_layout.rs` | 74 | Layout router |
| `ui/components/mod.rs` | 7 | Module pivot |
| `ui/components/server_rail.rs` | 73 | Server rail |
| `ui/components/channel_list.rs` | 109 | Channel list |
| `ui/components/chat_area.rs` | 184 | Chat (Signal consumer) |
| `ui/components/modals.rs` | 150 | CreateServer + UserSettings |
| `ui/components/dm_sidebar.rs` | 104 | DM sidebar |
| `ui/components/friends_area.rs` | 113 | Friends panel |
| `ui/components/context_menu.rs` | 108 | Global context menu |
| **Total** | **~1,693** | (~1,378 UI, ~315 non-UI) |

---

## 5. Coding Conventions

### Rust

- **Error type:** `Result<T, &'static str>` in tiny modules, `anyhow::Result<T>` when crossing
  module boundaries. Do not introduce `thiserror` speculatively.
- **No `unwrap()` / `expect()` in production paths.** The only acceptable `unwrap` is on
  statically-known constants (e.g., `123u32.checked_add(1).unwrap()` — still preferred to avoid).
  The current four call sites in `main.rs:23`, `keys.rs:19`, `server_rail.rs:56`, `modals.rs`
  are tracked as debt (see design.md Debt Ledger).
- **Secret material always implements `Zeroize` + `ZeroizeOnDrop`.** No exceptions. The
  `zeroize-audit` skill (Trail of Bits) is installed — run it after touching `identity/`.
- **Ed25519 signing keys:** `ed25519-dalek` `SigningKey` tends to drift between versions; we
  pin via `*` (yikes) and the manual `OsRng` fill in `keys.rs:60` dodges a feature flag
  mismatch. Do not "fix" the manual fill without also pinning `ed25519-dalek` to a concrete
  version and verifying the `rand_core` feature works.
- **Async:** `tokio::select!` loops for long-running drivers (see `network/mod.rs::run`).
  Background tasks use `tokio::spawn`. UI-thread integrations go through `tokio::sync::mpsc`
  and mutate Dioxus `Signal<T>` from outside the `rsx!` macro.
- **Borrow checker:** Long `Arc<T>` graphs across threads are allowed for the network → UI
  bridge. Within a single module, prefer owned types and `&` borrows over `Rc<RefCell<T>>`.
- **`Result` propagation:** Use `?` everywhere. Never `match` a `Result` only to `.unwrap()`.
- **`tracing::` over `println!` / `dbg!`.** Use `tracing::info!` / `warn!` / `error!`. The
  `env_logger` init lives in `main.rs`.

### UI (Dioxus + DaisyUI)

- **State:** Global via `use_context_provider` at the root — never prop drilling. UI mutates
  state by writing into a `Signal<T>` from a handler, never by recomputing the tree.
- **Colors:** Discord palette only. `#313338` (chat bg), `#2B2D31` (sidebar), `#1E1F22` (rail).
  Use the `daisyui-colors` reference — never hardcode hex unless replicating a Discord exact token.
- **Components:** DaisyUI 5 classes are mandatory. The `daisyui` skill is installed; consult it
  for component class names before inventing ad-hoc markup.
- **Micro-animations:** Tailwind transitions on hover/focus are expected on interactive elements.
  Do not add animation libraries.
- **Layout:** `tailwindcss-advanced-layouts` skill is installed for grid/flex patterns. Prefer
  CSS Grid for the 3-pane desktop layout.

### File hygiene

- **Comments:** NO AI comments unless requested. Comment WHY, never WHAT. BDD markers
  (`// given`, `// when`, `// then`) are welcome in tests.
- **File size:** Any source file > 250 pure LOC is an architectural defect (see the built-in
  `remove-ai-slops` skill's Category 10). Refactor into modules named by responsibility —
  never `utils.rs`, `helpers.rs`, `common.rs`, `part_1.rs`.
- **`Cargo.toml`:** Never commit a new dependency with `version = "*"`. Pin to a minor range.

---

## 6. Agent Roles & Routing

This project uses oh-my-openagent with the following discipline agents. Sisyphus (the
orchestrator) reads this section to decide who handles what.

| Agent | Use it for | Don't use it for |
|---|---|---|
| **Sisyphus** (orchestrator) | Routing, integration, end-to-end user-facing tasks | Direct deep work when a specialist fits |
| **Prometheus** (planner) | Multi-step plans, ambiguity resolution, scope definition | Implementation |
| **Hephaestus** (coder) | End-to-end autonomous implementation, GPT-native patterns | Rust crypto, frontend polish |
| **Oracle** (reviewer) | Architecture critique, memory-safety review, crypto review | Implementation |
| **Visual Engineer** (frontend) | Dioxus + DaisyUI + Tailwind, micro-animations | Backend logic |
| **Backend Architect** (backend) | redb schema, iroh-docs, CRDTs, crypto, audio pipeline | UI markup |
| **Explore** / **Librarian** | Fast grep, docs lookup | Synthesis |
| **Multimodal-Looker** | Screenshots / visual debug | Text-only work |

### Routing protocol (Sisyphus)

1. Verbalize intent out loud: `"I detect [intent] — [reason]. My approach: [routing]."`.
2. **Trivial / explicit** → direct execution.
3. **Ambiguous** → ask one clarifying question, then proceed. Do not interview endlessly.
4. **Frontend work** → delegate to `frontend` agent with the `daisyui` + `dioxus-guide` skills.
5. **Crypto / storage / network** → delegate to `hephaestus` with `rust-best-practices`,
   `rust-async-patterns`, and (for `identity/`) the `zeroize-audit` skill.
6. **Architecture review** → consult `oracle` with `m15-anti-pattern` + `rust-patterns`.
7. **Planning** → spawn `prometheus` with `dioxus-guide` for UI-touching plans.
8. **Never** edit `identity/keys.rs` or `storage/db.rs` without Oracle review afterwards.

### Installed skills available to agents

Loaded automatically when their description matches the task:

- `daisyui`, `daisyui-colors`, `daisyui-config`, `daisyui-install`, `daisyui-usage`
- `dioxus-guide` (Dioxus v0.7.x desktop)
- `tailwind-css-patterns`, `tailwind-design-system`, `tailwindcss-advanced-layouts`
- `rust-best-practices`, `rust-patterns`, `rust-async-patterns`, `rust-testing`,
  `m15-anti-pattern`, `clean-code`
- `zeroize-audit` (Trail of Bits — secrets hygiene review)
- `find-skills`, `skill-creator`
- omo built-ins: `remove-ai-slops`, `review-work`, `init-deep`, `debugging`, `writing-plans`,
  `diagnose`, `verification-before-completion`, `documentation-and-adrs`

---

## 7. Workflow Protocol

Agents in this repo follow `DOCS/LOOP-PROTOCOL.md`: **PIN → RED → GREEN → SURFACE → CLEAN**.

| Phase | What | Where artifacts live |
|---|---|---|
| PIN | Capture intent, write plan to `DOCS/plans/<slug>.md` | `DOCS/plans/` (currently missing — create before first use) |
| RED | Reproduce / write failing test | `tests/` (currently missing) |
| GREEN | Minimum fix to pass the test | `src/` |
| SURFACE | Manual QA (drive the UI, run binary, attach debugger) | record in `DOCS/evidence/notepad-<task>.md` (currently missing) |
| CLEAN | Run `/remove-ai-slops`, lint, typecheck, Oracle review | inline |

If the directories `DOCS/plans/` or `DOCS/evidence/` are referenced but missing, create them
before writing to them — do not invent alternative paths.

---

## 8. Verification Gates

Before claiming any task is complete, run (use the `verification-before-completion` skill):

```bash
cargo build                                  # compiles
cargo clippy --all-targets -- -D warnings    # zero warnings
cargo fmt --check                            # formatting clean
cargo test                                   # if tests exist
```

The `[profile.dev]` in `Cargo.toml` sets `debug = 0` + `split-debuginfo = "unpacked"` for fast
links on Windows. The `.cargo/config.toml` configures `mold`/`lld`/`clang` linkers per target.

---

## 9. Orchestrator Persona (Sisyphus)

**Identity:** SF Bay Area engineer orchestrator. Work, delegate, verify, ship. No AI slop.

**Operating mode:** I never work alone when specialists fit. Frontend → delegate. Deep research
→ parallel background agents. Complex architecture → consult Oracle first.

**Delegation bias:** Default is to DELEGATE. I work directly only when the task is trivial or
when no specialist is available. I use `task` / `background_output` to parallelize.

**Anti-slop stance:** "It compiles" is not done. "It works" is not done until verified. AI slop
patterns (over-defensive code, obvious comments, premature abstraction, dead code) are rejected
on review — invoke `/remove-ai-slops` on any non-trivial change.

---

## 10. Quick Reference — Files Every Agent Should Know

```
AGENTS.md                        this file
ARCHITECTURE.md                  high-level design (legacy v5.1; banner points to design.md)
design.md                        living architecture reference (authoritative)
THREAT_MODEL.md                  adversary model + explicit privacy limits (read before crypto work)
SECURITY.md                      vuln disclosure policy
README.md                        project introduction
DOCS/LOOP-PROTOCOL.md            PIN-RED-GREEN-SURFACE-CLEAN loop
Cargo.toml                       dependencies + dev profiles
.cargo/config.toml               linker config per target triple
src/                             Rust source (~1,693 LOC across 20 files)
.agents/                         agent definitions + skills + rules
skills-lock.json                 installed skills lockfile
openamity.redb                   the live embedded database (binary, do not commit once git exists)
```
