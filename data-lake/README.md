# 🏞️ `data-lake` — Almacenamiento Analítico (Apache Parquet)

Directorio/volumen local donde `stream-core` (Rust) persiste periódicamente los lotes de eventos válidos y enriquecidos en formato columnar **Apache Parquet**.

## Convención de archivos

Los archivos generados siguen el patrón:

```text
orders_YYYYMMDD_HHMMSS_<uuid8>.parquet
```

> Nota: Los archivos `*.parquet` generados en ejecución están ignorados por Git (`.gitignore`).

## Esquema Parquet

| Columna | Tipo Arrow / Parquet | Descripción |
| :--- | :--- | :--- |
| `event_timestamp` | `Timestamp(Millisecond, UTC)` | Marca de tiempo de procesamiento. |
| `sales_order_id` | `Int32` | Identificador de la orden de venta. |
| `territory_name` | `Utf8` | Nombre del territorio enriquecido. |
| `region_group` | `Utf8` | Región geográfica (`North America`, `Europe`, `Pacific`). |
| `product_name` | `Utf8` | Nombre del producto enriquecido. |
| `quantity` | `Int32` | Cantidad vendida (`> 0`). |
| `net_revenue` | `Float64` | Margen neto calculado. |
| `is_anomaly` | `Boolean` | Bandera de anomalía detectada. |

## Ejemplo de consulta rápida con DuckDB

```sql
SELECT region_group, COUNT(*) AS orders, ROUND(SUM(net_revenue), 2) AS total_net_revenue
FROM read_parquet('data-lake/orders_*.parquet')
GROUP BY region_group
ORDER BY total_net_revenue DESC;
```
