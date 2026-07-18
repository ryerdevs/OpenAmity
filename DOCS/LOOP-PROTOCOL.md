# OpenAmity Loop Protocol (Adapted from OhMyOpenAgent)

Este documento define el protocolo estricto de ejecución para cualquier agente (Sisyphus, Hephaestus, Prometheus, Oracle) que opere en el proyecto OpenAmity.

## Estructura de Directorios
- `DOCS/plans/`: Aquí se guardan los planes estratégicos generados por Prometheus. Nunca se empieza una implementación pesada sin un plan aquí.
- `DOCS/evidence/`: Aquí se guardan las evidencias de QA (logs, screenshots, resultados de curl) para probar que algo funciona en la realidad, no solo en los tests.

## El Loop de Ejecución (Hephaestus / Worker)
Cualquier agente que modifique código DEBE seguir el protocolo PIN → RED → GREEN → SURFACE → CLEAN.

1. **Bootstrap & Notepad**: El agente abre un archivo temporal (`DOCS/evidence/notepad-<tarea>.md`) para llevar el estado (Now, Todo, Findings).
2. **PIN & RED (Prueba Inicial)**: Antes de tocar código de producción, el agente escribe un test que falla, o ejecuta un comando que falla, y guarda la salida como evidencia de que el problema existe.
3. **GREEN (Implementación)**: El agente escribe el código de producción mínimo necesario para que la prueba pase.
4. **SURFACE (QA Manual)**: El agente DEBE probar el cambio en la superficie real (ej. ejecutar la UI web y probar un click, compilar el binario y ejecutar `--help`, o hacer un `curl`).
5. **CLEAN (Limpieza)**: El agente destruye cualquier proceso, servidor o navegador que haya levantado para QA.

## Verification Gate (Oracle)
Si la tarea toca infraestructura, concurrencia, bases de datos o arquitectura de carpetas, el orquestador (Sisyphus) DEBE pausar e invocar a `oracle` para que lea el PR o el diff. 
El veredicto de Oracle es **VINCULANTE**. Si hay errores, la tarea vuelve a Hephaestus.

## Reglas de Cierre (Stop Rules)
Ningún agente puede decir "He terminado" o "El código está listo" sin antes:
1. Proveer la ruta de la evidencia (`DOCS/evidence/...`).
2. Demostrar que los diagnósticos LSP están limpios.
3. Demostrar que la feature fue probada manualmente (SURFACE).
