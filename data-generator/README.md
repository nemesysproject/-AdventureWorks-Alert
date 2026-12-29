# 🐍 `data-generator` — Simulador CDC y Data Chaos (Python)

Proyecto en **Python 3.12** encargado de extraer órdenes desde `AdventureWorks2025` (o generarlas sintéticamente) y publicarlas en tiempo real al topic `orders_stream` de **Redpanda / Kafka**, inyectando opcionalmente datos sucios (*Data Chaos*) para validar la cuarentena (DLQ) y anomalías.

## Estructura

```text
data-generator/
├── pyproject.toml       # Dependencias y configuración de Ruff / Pytest
├── config.yml           # Configuración YAML del productor, SQL Server y caos
├── docker-compose.yml   # Ejecución standalone del servicio en Docker
├── Dockerfile           # Imagen de contenedor Python 3.12
├── src/                 # Código fuente del productor y generador de caos
└── tests/               # Pruebas unitarias
```

## Scripts YML incluidos

* [`config.yml`](./config.yml): Define broker Kafka, topic, conexión a SQL Server, tasa de eventos y probabilidades de caos/anomalías.
* [`docker-compose.yml`](./docker-compose.yml): Permite levantar `data-generator` de forma aislada contra un Redpanda existente.
* [`../.github/workflows/data-generator.yml`](../.github/workflows/data-generator.yml): Pipeline CI con `ruff`, `pytest` y validación de `docker build`.

## Ejecución local

```bash
python -m venv .venv
# Windows PowerShell:
.venv\Scripts\Activate.ps1
pip install -e ".[dev]"
python -m src.producer
```

### Pruebas y lint

```bash
ruff check src tests
pytest -v
```
