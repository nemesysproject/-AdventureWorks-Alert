# ⚙️ GitHub Actions Workflows (`.github/workflows`)

Este directorio contiene los pipelines de Integración Continua (CI) independientes para cada uno de los proyectos de **AdventureWorks Live Pulse**.

## Workflows disponibles

| Archivo | Proyecto | Disparador (`paths`) | Pasos principales |
| :--- | :--- | :--- | :--- |
| [`data-generator.yml`](./data-generator.yml) | `data-generator/` (Python 3.12) | `data-generator/**` | Instalación con `pyproject.toml`, lint con `ruff`, pruebas con `pytest` y validación de build Docker. |
| [`stream-core.yml`](./stream-core.yml) | `stream-core/` (Rust) | `stream-core/**` | Dependencias nativas (`cmake`, `libssl-dev`), `cargo fmt --check`, `cargo clippy`, `cargo test` y `cargo build --release`. |
| [`live-dashboard.yml`](./live-dashboard.yml) | `live-dashboard/` (Angular 18+) | `live-dashboard/**` | Instalación con `npm`, verificación de tipos (`tsc --noEmit`) y compilación de producción (`npm run build`). |

## Ejecución local equivalente

- **Python:** `cd data-generator && ruff check src tests && pytest`
- **Rust:** `cd stream-core && cargo fmt --check && cargo clippy && cargo test`
- **Angular:** `cd live-dashboard && npm install && npm run build`
