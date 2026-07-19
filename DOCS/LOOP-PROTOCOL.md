# OpenAmity Loop Protocol

Define el protocolo de ejecución para cualquier agente que opere en el repositorio
OpenAmity. Aplica a todo trabajo que modifique código, arquitectura o revise cambios.

## Estructura de Directorios

- `DOCS/plans/` — Planes estratégicos antes de implementación pesada. Una feature no
  trivial no se empieza sin un plan aquí. Planes cerrados se mantienen como historial.
- `DOCS/evidence/` — Evidencia de QA (logs, screenshots, salidas de comandos). Demuestra
  que algo funciona en la realidad, no solo en los tests.

## Loop de Ejecución

Cualquier agente que modifique código de producción sigue el protocolo
**PIN → RED → GREEN → SURFACE → CLEAN**.

1. **Bootstrap & Notepad**: Abrir `DOCS/evidence/notepad-<tarea>.md` para registrar estado
   (Now, Todo, Findings, decisiones). Si el archivo no existe, crearlo.
2. **PIN**: Escribir o refrescar el plan en `DOCS/plans/<slug>.md` (cuando aplique) y leer
   `AGENTS.md` + `design.md` antes de tocar código de producción.
3. **RED**: Antes de tocar código de producción, escribir un test que falle o ejecutar un
   comando que falle, y guardar la salida como evidencia de que el problema existe.
4. **GREEN**: Escribir el código de producción mínimo necesario para que la prueba pase.
5. **SURFACE**: Probar el cambio en la superficie real — ejecutar la GUI, compilar el
   binario y correr `--help`, hacer un `curl`, etc. No es suficiente con tests pasando.
6. **CLEAN**: Destruir cualquier proceso, servidor o navegador levantado para QA. Aplicar
   `cargo fmt`, `cargo clippy --all-targets -- -D warnings`. Guardar evidencias.

## Verification Gate

Para cambios que tocan infraestructura, criptografía, concurrencia, bases de datos o la
estructura de carpetas: pausar y pedir a un agente de revisión (role de reviewer, no a un
nombre específico) que lea el diff. El veredicto del revisor es **vinculante**. Si hay
errores que bloquean, el cambio vuelve al implementador.

## Stop Rules — cuándo declarar "terminado"

Ningún agente puede decir "he terminado" o "el código está listo" sin antes:

1. Proveer la ruta de la evidencia en `DOCS/evidence/`.
2. Demostrar que los diagnósticos del compilador (`cargo check`, `cargo clippy -- -D warnings`)
   están limpios en los archivos modificados.
3. Demostrar que la feature fue probada en su superficie real (SURFACE).

Si una de las tres no se puede satisfacer, declarar el gap explícitamente en el mensaje
final — no callarlo.
