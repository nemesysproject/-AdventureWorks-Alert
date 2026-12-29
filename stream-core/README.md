# 🦀 `stream-core` — Motor ETL en Tiempo Real (Rust)

Motor de procesamiento de eventos construido en **Rust** (`tokio`, `rdkafka`, `dashmap`, `axum`, `arrow`, `parquet`). Consume mensajes desde Redpanda/Kafka, valida esquemas, enriquece en memoria con latencia sub-milisegundo, detecta anomalías, aísla datos corruptos en una **Dead Letter Queue (DLQ)**, persiste lotes en **Apache Parquet** y transmite métricas en vivo por **WebSockets**.

## Estructura

```text
stream-core/
├── Cargo.toml           # Manifiesto de crates y dependencias Rust
├── config.yml           # Configuración YAML de Kafka, WebSockets, Parquet y anomalías
├── docker-compose.yml   # Ejecución standalone en contenedor
├── Dockerfile           # Build multi-stage en Rust
└── src/                 # Código fuente del motor ETL
```

## Scripts YML incluidos

* [`config.yml`](./config.yml): Parámetros de Kafka (`orders_stream`, `dlq`), puerto WebSocket (`0.0.0.0:3000`), carpeta Parquet (`../data-lake`) y umbral de anomalías (`10000.0`).
* [`docker-compose.yml`](./docker-compose.yml): Orquestación aislada del servicio con montaje al volumen `../data-lake`.
* [`../.github/workflows/stream-core.yml`](../.github/workflows/stream-core.yml): Pipeline CI (`cargo fmt --check`, `cargo clippy`, `cargo test`, `cargo build --release`).

## Endpoints expuestos

* `GET /health`: Estado de salud del servicio (`{"status": "ok", "service": "stream-core"}`).
* `WS /ws/events`: Stream en tiempo real de objetos JSON `EnrichedEvent`.

## Ejecución local

```bash
cargo run --release
```

### Verificación y pruebas

```bash
cargo fmt --all -- --check
cargo clippy --all-targets
cargo test
```
