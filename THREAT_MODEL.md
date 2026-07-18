# Modelo de Amenazas (OpenAmity)

Un proyecto que se declara de "Privacidad Extrema" necesita decir explícitamente qué protege, de quién, y qué no promete.

## Adversarios considerados (dentro de alcance)

| Adversario | Capacidad asumida | Objetivo típico |
| :--- | :--- | :--- |
| **Miembro malicioso de un servidor** | Device Key válida, algún rol asignado | Abusar de permisos, floodear (mensajes y/o almacenamiento), forjar mensajes, escalar privilegios. |
| **Ex-miembro expulsado/baneado** | Conserva su identidad y su copia local de los docs | Seguir escribiendo, reingresar. |
| **Dispositivo robado o perdido** | Acceso físico al hardware, PIN débil o ausente | Extraer historial, suplantar al dueño, y si la Root Key está cacheada, secuestrar la identidad completa. |
| **Operador de un relay (público o propio)** | Enruta paquetes QUIC cifrados | Ver metadata de conexión (quién habla con quién, cuándo). |
| **Atacante de red pasivo (ISP, Wi-Fi)** | Observa tráfico cifrado en tránsito | Análisis de tráfico, fingerprinting. |
| **Fork malicioso del cliente (open source)** | Distribuye un binario modificado | Robar Root Keys, exfiltrar contenido ya descifrado. |
| **Atacante remoto sin credenciales** | Solo conoce un `openspeak://invite/...` filtrado | Unirse sin autorización, floodear intentos de unión. |

## Garantías (lo que el diseño SÍ promete)

*   **Confidencialidad de contenido en tránsito:** Relays y observadores de red no leen mensajes, archivos ni audio (E2EE vía QUIC + capa de aplicación).
*   **Integridad de autoría:** Todo mensaje está firmado con una Device Key; no se puede forjar contenido en nombre de otro miembro sin su clave privada.
*   **Confidencialidad en reposo:** Sin el PIN correcto, el contenido de la DB local es computacionalmente inviable de recuperar (dependiendo de la fuerza del PIN).
*   **Revocabilidad de dispositivos:** Un dispositivo comprometido puede excluirse de la red por el resto de los peers honestos mediante la Root Key.
*   **Contención de flood a nivel de almacenamiento:** Un autor sin permisos válidos o baneado no puede forzar a los clientes honestos a retener indefinidamente sus escrituras.

## Límites explícitos (lo que el diseño NO promete en el MVP)

*   **No hay protección contra análisis de metadata de red:** Un relay o un observador de red ve cuándo y con quién se conecta un NodeId, aunque no vea el contenido.
*   **No hay Sybil resistance:** Crear una identidad nueva (Root Key) es gratis. La mitigación es administrativa (aprobación manual en servidores).
*   **El borrado no está criptográficamente garantizado en toda la red:** En un sistema de documentos replicados (CRDT), "eliminar" es best-effort.
*   **No hay defensa contra un cliente forkeado:** Un cliente modificado puede ignorar las reglas localmente, pero no forzar a pares honestos a aceptarlas.
*   **Contadores distribuidos (`max_uses`) son best-effort:** Las redenciones concurrentes pueden exceder momentáneamente los límites en invitaciones.
*   **Vigilancia masiva:** No se audita resistencia a un adversario con capacidad de vigilancia masiva de tráfico a nivel de Internet para este MVP.
