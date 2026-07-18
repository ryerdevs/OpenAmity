# Security Policy

## Supported Versions
Solo la última versión estable (main branch / release más reciente) recibe actualizaciones de seguridad.

## Reporting a Vulnerability

Si has encontrado una vulnerabilidad de seguridad en OpenAmity, **por favor no la hagas pública inmediatamente**. 

Reporta los detalles directamente a los mantenedores enviando un correo electrónico a (email pendiente) / o abriendo un reporte privado de vulnerabilidad en GitHub. 

Idealmente, envía la información cifrada usando nuestra clave PGP (pendiente).

**Tiempos de respuesta esperados:**
- Acuse de recibo: Dentro de 48 horas.
- Evaluación de impacto: Dentro de 7 días.
- Desarrollo del parche: Dependiendo de la criticidad.

Solicitamos una política de embargo donde la vulnerabilidad se mantiene en privado hasta que el equipo de OpenAmity publique una versión corregida.

## Auditoría y Dependencias
Se recomienda verificar los repositorios de seguridad y los archivos SBOM (Software Bill of Materials) generados por CI/CD. Todo reporte o CVE de cadenas criptográficas de bajo nivel (ej. `chacha20poly1305`, `argon2`, `ed25519-dalek`, `iroh`) debe tratarse con urgencia crítica.
