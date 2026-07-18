# OpenAmity

**OpenAmity** es una plataforma de comunicación P2P pura (estilo Discord) diseñada bajo la filosofía de **"Hacer más con menos"** y **Privacidad Extrema**.

Este proyecto se enfoca en ser 100% Serverless, con Cero Configuración y escrito en **Rust Puro** (Búnker Rust). 

**Plataforma Objetivo (MVP v5):** Desktop (Windows, Linux, macOS). No incluye sincronización de cuentas multi-dispositivo en vivo, ni soporte móvil.

## Filosofía de Diseño
- **Búnker Rust:** Todo el stack está implementado o porteado a Rust puro.
- **Sin cuentas centralizadas:** Identidad basada en frase semilla BIP39 (12 palabras) y llaves Ed25519 locales (`Device Keys`). 
- **CRDTs para todo:** El historial, la configuración de la comunidad y la auditoría se sincronizan mediante `iroh-docs`.
- **E2EE con QUIC:** Confidencialidad total de texto y voz en tránsito.
- **Anti-flood y Moderación resiliente:** Políticas criptográficas estrictas más descartes de aplicación local.

## Empezando
Este proyecto utiliza `cargo`.
```bash
cargo build
cargo run
```

## Estructura del Proyecto
- `AGENTS.md`: Reglas y directrices de arquitectura para Agentes de IA que contribuyan a este código.
- `design.md`: Referencia de arquitectura viva (autoritativa cuando está presente).
- `ARCHITECTURE.md`: Plan de arquitectura v5.1 congelado (puede desactualizarse).
- `THREAT_MODEL.md`: Modelo de Amenazas del sistema, compromisos criptográficos y límites explícitos de privacidad.
- `SECURITY.md`: Política de seguridad, divulgación responsable y reporte de vulnerabilidades.
- `src/`: Código fuente del proyecto (Dioxus, iroh, etc).

## Dependencias Clave (MVP v5)
- **GUI:** `dioxus` (desktop)
- **Red P2P:** `iroh` (v1.0+)
- **Audio:** `cpal`, `opus`, `sonora`, `rubato`
- **Almacenamiento Local:** `redb` cifrado con `XChaCha20-Poly1305` y derivación `Argon2id`
