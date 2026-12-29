# ⚙️ `stream-core/src`

Módulos internos del motor ETL en Rust.

## Módulos

| Archivo | Responsabilidad |
| :--- | :--- |
| `main.rs` | Orquesta el consumidor Kafka (`rdkafka`), productor DLQ, escritor batch Parquet y servidor Axum. |
| `config.rs` | Carga `config.yml` con soporte para variables de entorno (`KAFKA_BROKERS`, `WS_BIND_ADDR`, `PARQUET_OUTPUT_DIR`). |
| `models.rs` | Estructuras Serde: `OrderEvent` (entrada), `EnrichedEvent` (esquema plano de salida) y `DlqRecord`. |
| `cache.rs` | Caché concurrente `DashMap` con dimensiones maestras de productos y territorios. |
| `processor.rs` | Validación, enriquecimiento, cálculo de `net_revenue`, detección de anomalías y pruebas unitarias. |
| `parquet_writer.rs` | Conversión de lotes `EnrichedEvent` a `RecordBatch` de Apache Arrow y escritura `.parquet`. |
| `ws_server.rs` | Router de Axum con endpoints `/health` y `/ws/events` sobre canales `tokio::sync::broadcast`. |
