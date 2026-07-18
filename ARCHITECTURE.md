# OpenAmity - Plan de Arquitectura Definitivo (v5.1 - Dioxus Edition)

> ⚠ **Documento congelado (v5.1).** La referencia de arquitectura autoritativa y viva es
> `design.md`. Si este archivo y `design.md` discrepan, `design.md` gana. Algunas secciones
> aquí describen módulos (`domain`, `audio`) como si existieran — hoy son planificados (ver
> `design.md` §2.2) y no deben tratarse como implementados.

**Filosofía:** "Hacer más con menos" (Minimalismo, Rust Puro, 100% Serverless, Privacidad Extrema).  
**Plataforma objetivo:** PC (Windows, Linux, macOS). Desktop-only por ahora.  
**Stack Visual:** Dioxus (Retained Mode) + TailwindCSS + DaisyUI.

---

## 1. Principios del Sistema y Amenazas
OpenAmity es un búnker. No promete protegerte de adversarios pasivos de red (tu ISP sabrá con quién te conectas), pero garantiza:
- **Confidencialidad en tránsito:** E2EE vía QUIC + capa de aplicación.
- **Integridad de autoría:** Nadie puede falsificar tus mensajes (firmas Ed25519).
- **Contención de flood:** Un peer baneado no puede forzarte a almacenar su basura.

---

## 2. Identidad y Criptografía (Capa `identity`)
La identidad es descentralizada y no depende de ningún servidor.
- **Root Key:** Generada localmente a partir de una Frase Semilla BIP39 (12 palabras). Se usa exclusivamente para firmar "Device Keys" o revocar dispositivos robados. 
- **Cifrado en Reposo:** La base de datos local (`redb`) se cifra usando XChaCha20-Poly1305.
- **Protección local:** Para no pedir la semilla cada vez que abres la app, se utiliza un PIN corto. Este PIN pasa por **Argon2id** (memory-hard) para generar la llave de cifrado local.
- **Higiene de Memoria:** Las llaves criptográficas en RAM utilizan el trait `Zeroize` para borrarse físicamente de la memoria en cuanto dejan de ser necesarias, mitigando ataques de cold-boot.

---

## 3. Estructura de Dominio (Domain-Driven Design)
Para mantener a raya el "Borrow Checker" y prevenir código espagueti, el proyecto se divide estrictamente.
Los módulos **existentes hoy** son: `identity`, `storage`, `network`, `ui` (+ `app` y `main`).
`domain` y `audio` son **planificados** (ver `design.md` §2.2). No crear especulativamente.

- `domain` *(planificado)*: Lógica pura de negocio, roles, permisos. Sin dependencias externas.
- `identity`: Criptografía (BIP39, Ed25519, Argon2id).
- `storage`: Base de datos local (`redb`). Todo lo que se guarda pasa por un cifrado transparente en esta capa.
- `network`: P2P usando `iroh`, `iroh-docs` (CRDTs) y `iroh-blobs`.
- `audio` *(planificado)*: Captura y procesamiento de voz (`cpal`, `opus`, `sonora`).
- `ui`: Interfaz visual en Dioxus.

---

## 4. Gestión de Estado en Dioxus (UI Layer)
La aplicación descarta la técnica de pasar datos de componente a componente (Prop Drilling).
- **Global State:** Se utiliza `use_context_provider` en la raíz (`app.rs`) para proveer un estado global encapsulado en `Signal<T>` de Dioxus.
- **Comunicación UI <-> Red:** El hilo principal corre la UI (Dioxus). Un hilo secundario asíncrono (Tokio) corre el nodo P2P (`iroh`). Se comunican a través de canales `tokio::sync::mpsc` y actualizando el `Signal` global para forzar la re-renderización reactiva.

---

## 5. Red P2P y Consenso (Capa `network`)
Se delega la responsabilidad de sincronización a `iroh`:
- **CRDTs (Conflict-free Replicated Data Types):** Se utiliza `iroh-docs` para crear documentos "append-only". Cada canal de texto, configuración de servidor y estado de presencia (online/offline) es un documento replicado.
- **Moderación en Capa de Aplicación:** Dado que iroh-docs permite escribir a todos, el cliente local filtra los mensajes visualmente. Si un usuario está baneado o no tiene el rol, su escritura es descartada por la UI local y borrada de `redb` ("Mejor esfuerzo").

---

## 6. Pipeline de Audio
- **Captura:** `cpal` para el micrófono.
- **Procesamiento:** `sonora` para la cancelación de eco acústico (AEC) y supresión de ruido en Rust puro.
- **Codificación:** `opus` para comprimir la voz y enviarla a través de streams QUIC directos de `iroh`. Límite del MVP: 10 personas simultáneas en canal de voz.
