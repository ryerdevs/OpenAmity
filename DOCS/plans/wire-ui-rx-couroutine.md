# Plan — Wire `ui_rx` into a UI drain coroutine

> LOOP-PROTOCOL: PIN phase. Fecha: 2026-07-17. Owner: Sisyphus (GLM-5.2).
> Tracked as Debt #1 (primary) + Debt #3 (send echo, referenced in design.md §3.4).

## Intent (verbalizado)

`main.rs:18-19` cria dos canales mpsc. `ui_tx` y `ui_rx` quedan sin consumir en el hilo UI
(warnings `unused_variable`), por lo que `NetworkMessage::MessageReceived` producido por la
capa `network` cae al vacío. **Debt #1 = el blocker funcional #1**: la app no puede mostrar
mensajes P2P recibidos. design.md §3.4 describe el fix; este plan lo ejecuta.

## Scope

- **Debt #1 (drain)** — `app.rs`: declarar `UI_BRIDGE: OnceLock<UiBridge>` (singleton app-wide).
  `main.rs`: poblar el bridge antes de `launch`. `App`: spawn un `use_resource` que hace
  `take()` del receiver y lo drena (`rx.recv().await`), escribiendo `MessageReceived` en
  `Signal<Vec<Message>>` (contexto provisto en `app.rs:18`).
- **Debt #3 (send echo)** — `chat_area.rs::send_msg`: fire
  `NetworkMessage::SendMessage { channel_id, content }` por `try_send` (best-effort, no bloquea
  UI) antes del echo local. `channel_id` queda hardcoded a `"general"` hasta Debt #5.
- **Refactor menor (testable seam)** — extraer `apply_received_message(state, msg)` como
  función pura (sin Signal, sin async) para que el contrato "NetworkMessage → Message push"
  sea testeable sin el runtime de Dioxus.

## Decisiones

1. **`OnceLock` estático vs props.** App es `pub fn App() -> Element` sin props. Pasar
   `mpsc::Receiver` (!Clone) y `mpsc::Sender` (Clone pero sin `PartialEq`) por props exigiría
   newtypes con `impl PartialEq` manual. `OnceLock<UiBridge>` es el patrón reconocido para
   singletons app-wide y mantiene `LaunchBuilder::desktop().launch(App)` sin cambios → diff
   mínimo, ceros cambios en el call site del launcher.
2. **`use_resource` vs `use_coroutine`.** El skill `dioxus-guide` documenta `use_resource`
   (conocido-bueno). Para un future infinito que nunca resuelve, `use_resource` es aceptable:
   el `Resource<()>` queda en "pending" pero los side-effects (escrituras al Signal) ocurren.
   Propiedad idempotente: si `use_resource` re-corre, `rx_slot.take()` devuelve `None` y la
   2ª invocación sale limpiamente — solo un drain loop vive.
3. **Mutex poisoned-recovery.** `Arc<Mutex<Option<Receiver>>>` para tomar el receiver una
   vez. `lock().unwrap()` violaría AGENTS.md §5 (no unwrap en producción). Uso
   `lock().unwrap_or_else(|e| e.into_inner())` (recover del mutex envenenado, patrón std).
4. **`try_send` (no `send().await`)** en `send_msg` — el handler corre sync en el UI thread;
   no podemos `await`. Si el canal está lleno, drop silencioso (best-effort, matching
   ADR-0005 "moderación best-effort").
5. **Red extract.** Extraer `apply_received_message` pura NO es over-engineering: es el
   seam testeable y mantiene el cuerpo del coroutine trivial. Cumple clean-code (single
   responsibility) y habilita `cargo test` (Debt #10 — primer test del repo).

## No-Go (fuera de scope)

- No persistir `iroh-docs` (Debt #2 — Phase 1/2 separado).
- No tocar `identity/keys.rs` ni `storage/db.rs` (AGENTS.md §8 mandataría Oracle binding).
- No agregar `src/lib.rs` para tests de integración (refactor de scope; unit test en `app.rs`
  es suficiente para RED y no rompe el bin crate). Deferir `tests/` a Debt #10 Phase 2.

## Tests planeados

- `apply_received_message_appends_to_state` — `MessageReceived` empuja 1 Message con los
  campos correctos.
- `non_received_messages_are_ignored` — `NetworkMessage::Error { .. }` no muta el state.

## Verification Gate (Oracle)

LOOP-PROTOCOL §"Verification Gate" exige Oracle binding para tareas que tocan concurrencia.
Se invocará un subagente `general` con persona Oracle + skills `m15-anti-pattern` +
`rust-async-patterns` tras GREEN, antes de declarar done.
