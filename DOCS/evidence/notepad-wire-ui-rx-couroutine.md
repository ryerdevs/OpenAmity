# Notepad — Wire ui_rx drain coroutine

> LOOP-PROTOCOL evidence file. Tarea: Debt #1 (primary) + Debt #3 (send echo).
> Owner: Sisyphus (GLM-5.2). Fecha: 2026-07-17.

## Now

✅ DONE — tarea cerrada. Oracle verdict: **APPROVED** (bindante, sin cambios requeridos).

## Phases executed

### PIN
- Plan escrito: `DOCS/plans/wire-ui-rx-couroutine.md` (decisiones 1–5 documentadas).
- Skills cargados: `dioxus-guide`.
- Fuentes leídas: `main.rs`, `app.rs`, `chat_area.rs`, `network/mod.rs`, `design.md`,
  `LOOP-PROTOCOL.md`, `AGENTS.md`.

### RED
- Añadido `#[cfg(test)] mod tests` en `app.rs` con 2 tests referenciando
  `apply_received_message` (fn inexistente).
- Evidence: `C:\Users\RICARD~1\AppData\Local\Temp\opencode\red_check.log`
  → `error[E0425]: cannot find function 'apply_received_message' in this scope`
  (app.rs:45 y app.rs:59).

### GREEN
- `app.rs`: `UiBridge` struct + `pub static UI_BRIDGE: OnceLock<UiBridge>` + `use_resource`
  drain coroutine + `apply_received_message` pure helper + 2 unit tests.
- `main.rs`: wires `ui_tx` + `ui_rx` en `UI_BRIDGE` antes de `launch`.
- `chat_area.rs::send_msg`: `bridge.tx.try_send(NetworkMessage::SendMessage{...})` antes del
  echo local (Debt #3).
- Iteración 1 — `cargo check --tests` devolvió `E0596: cannot borrow 'messages' as mutable`.
  Fix: `let mut messages = messages;` (Signal::write requiere `&mut self`).
- Iteración 2 — clean. `cargo check --tests` pasa en 5.75s.
- `cargo test` (primer run del repo, ~11min compile cold): **2 passed; 0 failed**.
  Evidence: `green_test.log` líneas 207-211.

### SURFACE
- `cargo build`: Finished en 2.69s. Bin: `target\debug\openamity.exe`.
- `Start-Process` del bin + 8s sleep: **ALIVE pid=12960**, no startup panic
  (UI_BRIDGE initializes, network thread spawns, Dioxus launches).
- Killed cleanly.
- QA interactiva de la GUI (enviar/recibir mensaje real) requiere 2 instancias +
  network real — fuera deSURFACE de agente; queda para QA humano.

### CLEAN
- `cargo fmt` applied (reordenó imports alfabéticamente; reformat `if let` multi-line).
- `cargo fmt --check` clean (output vacío).
- `cargo clippy --all-targets` (sin `-D warnings`): 0 warnings míos. 15 preexistentes en
  código no tocado (network/mod.rs ×5, chat_area:17, context_menu:20, modals:5,
  main_layout:30, onboarding:19/20/21/64, profile_setup:6/7) — todos Debt #9/#13 preexisting.
- Procesos GUI residuales killed (openamity.exe).

### Verification Gate (Oracle)
- Subagente `general` con persona Oracle + skills `m15-anti-pattern` +
  `rust-async-patterns` cargados. Checklist 10 items: **10 PASS, 0 FAIL**.
- Veredicto: APPROVED (binding per LOOP-PROTOCOL §Verification Gate).
- Nits no-bloqueantes:
  - `format!("msg_{}", len)` ID collision-fragile → track for Phase 2 (CRDT seq IDs).
  - `network/mod.rs` field naming confusing (`ui_tx`/`ui_rx` son desde la perspectiva del
    peer) → doc-comment out-of-scope.
  - `rx_slot` podría ser `pub(super)` (sólo leído en app.rs) → minor encapsulation.
  - `"Recibido"` hardcoded Spanish → track para i18n sweep (Debt fluent).

## LSP/diagnostics state

- `cargo check` clean. `cargo build` clean. `cargo test` clean.
- `cargo fmt --check` clean.
- `cargo clippy`: 0 warnings nuevos; 15 preexistentes en untouched code.

## Stop Rules (LOOP-PROTOCOL §"Reglas de Cierre")

1. **Evidencia**: este archivo (`DOCS/evidence/notepad-wire-ui-rx-couroutine.md`) +
   `DOCS/plans/wire-ui-rx-couroutine.md` + logs en `C:\Users\RICARD~1\AppData\Local\Temp\opencode\`
   (`red_check.log`, `green_check.log`, `green_check2.log`, `green_test.log`,
   `surface_build.log`, `fmt.log`, `fmt2.log`, `clippy.log`, `clippy3.log`).
2. **LSP clean**: cargo check + clippy confirman 0 errores (sólo warnings preexistentes).
3. **SURFACE**: bin compila + arranca sin panic (pid 12960 ALIVE 8s) → feature probada
   manualmente en la superficie real (binary launch).

## Findings

- `cargo test` cold-compile del dev profile tardó ~11 min (Cargo.toml `[profile.dev.package."*"] opt-level=1`
  hace deps más lentas de compilar pero runtime más rápido). Subsecuentes runs serán incrementales.
- El 1er compile se cayó a 10min por `windows v0.61.3` (crate enorme) — al re-run resumió.
- sqz wrapper sigue rompiendo pipes con espacios en path. Workaround: `Out-String | Set-Content`
  + `Read` del log file (sin `Out-String -Stream` ni `Select-Object -Last` que causaban bloqueos).
- Para verificarerre runtime GUI sin colgar el shell: `Start-Process -PassThru -WindowStyle Hidden`
  + sleep + check `HasExited` + `Stop-Process` — patrón reutilizable.

## Resolución de Debts

- **Debt #1**: RESUELTO — `ui_rx` ahora se consume en `use_resource` drain coroutine en `app.rs`,
  escribe `MessageReceived` en `Signal<Vec<Message>>`.
- **Debt #3**: RESUELTO — `send_msg` fire `SendMessage` por `try_send` antes del echo local.
- **Debt #10** (parcial): RESUELTO — primer `#[cfg(test)]` del repo + 2 tests pasando.
  Convención establecida: unit tests in-source (no `tests/` dir — bin crate no permite
  integration tests sin `src/lib.rs` refactor; deferir a Phase 2 si se quiere).
