# 🛠️ `scripts` — Automatización de Compilación, Pruebas y Despliegue

Este directorio contiene los scripts de automatización multiplataforma para compilar, probar y desplegar los proyectos de **AdventureWorks Live Pulse** (`data-generator`, `stream-core` y `live-dashboard`).

## Scripts disponibles

| Archivo | Plataforma | Descripción |
| :--- | :--- | :--- |
| [`pipeline.sh`](./pipeline.sh) | Linux / macOS / WSL / Git Bash | Ejecuta `build`, `test`, `deploy`, `stop` o `all` sobre todos los proyectos o uno específico. |
| [`pipeline.ps1`](./pipeline.ps1) | Windows PowerShell 5.1+ / PowerShell 7+ | Equivalente nativo en PowerShell con parámetros tipados `-Action` y `-Target`. |

## Ejemplos de uso

### Windows (PowerShell)

```powershell
# Compilar, probar y desplegar todo el ecosistema
.\scripts\pipeline.ps1 -Action all

# Solo compilar todos los proyectos
.\scripts\pipeline.ps1 -Action build

# Ejecutar pruebas solo en stream-core (Rust)
.\scripts\pipeline.ps1 -Action test -Target stream-core

# Desplegar con Docker Compose
.\scripts\pipeline.ps1 -Action deploy

# Detener los contenedores
.\scripts\pipeline.ps1 -Action stop
```

### Linux / macOS / Git Bash

```bash
chmod +x ./scripts/pipeline.sh

# Compilar, probar y desplegar todo
./scripts/pipeline.sh all

# Solo ejecutar pruebas de data-generator (Python)
./scripts/pipeline.sh test data-generator

# Desplegar con Docker Compose
./scripts/pipeline.sh deploy

# Detener los contenedores
./scripts/pipeline.sh stop
```
