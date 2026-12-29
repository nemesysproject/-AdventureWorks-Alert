# 🚀 AdventureWorks Live Pulse

> **Pipeline de Ingeniería de Datos en Tiempo Real (Streaming + Batch)** construido sobre la base de datos `AdventureWorks2025`, utilizando **Python** para simulación/ingesta, **Rust** como motor de procesamiento ultrarrápido y **Angular** para visualización reactiva.

---

## 📋 Descripción del Proyecto

**AdventureWorks Live Pulse** transforma la base de datos transaccional estática `AdventureWorks2025` en un ecosistema dinámico de eventos en vivo. El objetivo de este proyecto es resolver retos reales de ingeniería de datos:

* **Simulación de CDC (Change Data Capture):** Extracción y emisión continua de órdenes de venta e inventario.
* **Data Quality & Cuarentena:** Detección y aislamiento de registros corruptos mediante *Dead Letter Queues* (DLQ).
* **Enriquecimiento en Memoria:** Cruce de flujos de eventos con dimensiones maestras con latencia sub-milisegundo.
* **Detección de Anomalías:** Alertas automáticas por quiebres de stock (`SafetyStockLevel`) y transacciones inusuales.
* **Almacenamiento Lakehouse:** Persistencia eficiente en formato columnar **Apache Parquet**.
* **Visualización en Vivo:** Dashboard reactivo alimentado vía WebSockets sin necesidad de recargas o *polling*.

---

## 🏗️ Arquitectura del Sistema

El sistema implementa una arquitectura orientada a eventos (*Event-Driven*) dividida en cuatro capas principales:

```text
+-------------------+       +-------------------+       +-----------------------+

|  AdventureWorks   |       |  Data Producer    |       |    Message Broker     |
|   (SQL Server)    | ----> |     (Python)      | ----> |   (Redpanda / Kafka)  |
+-------------------+       +-------------------+       +-----------------------+
                                                                    |
        +-----------------------------------------------------------+
        | (Topic: orders_stream)
        v
+-------------------------------------------------------------------+

|                     CORE ENGINE (RUST)                            |
|  1. Deserialización & Validación de Esquemas (Serde)              |
|  2. Enriquecimiento en Caché (DashMap: Products & Territories)    |
|  3. Detección de Anomalías & Agregaciones por Ventana             |
+-------------------------------------------------------------------+

        |                             |                             |
        | (Datos Sucios)              | (Batch / Histórico)         | (Métricas en Vivo)
        v                             v                             v
+-------------------+       +-------------------+       +-----------------------+

| Dead Letter Queue |       |  Data Lakehouse   |       |   Live Dashboard      |
|  (Topic: dlq)     |       | (Archivos Parquet)|       | (Angular + WebSockets)|
+-------------------+       +-------------------+       +-----------------------+
```

### Stack Tecnológico

| Componente | Tecnología | Justificación Técnica |
| :--- | :--- | :--- |
| **Base de Datos Origen** | SQL Server (`AdventureWorks2025`) | Fuente OLTP empresarial estándar. |
| **Ingesta / Simulador** | Python 3.12 (`SQLAlchemy`, `confluent-kafka`) | Ecosistema maduro para extracción rápida y generación de datos sintéticos/sucios. |
| **Message Broker** | Redpanda (Compatible con Kafka) | Bajo consumo de recursos en local sin dependencia de Zookeeper/JVM. |
| **Motor Core (ETL)** | Rust (`tokio`, `rdkafka`, `axum`, `arrow`) | Seguridad de memoria, concurrencia real y latencia mínima en el procesamiento. |
| **Almacenamiento** | Apache Parquet | Formato columnar comprimido ideal para analítica posterior (DuckDB / Polars). |
| **Frontend** | Angular 18+ (Signals + RxJS) | Gestión de estado reactivo de alta frecuencia para gráficos en tiempo real. |

---

## 🗄️ Modelo de Datos

El pipeline consume un subconjunto de tablas del esquema OLTP original para construir un modelo analítico desnormalizado en tiempo real.

### 1. Tablas Origen (`AdventureWorks2025`)

* **`Sales.SalesOrderHeader`**: Cabecera de la orden (`SalesOrderID`, `OrderDate`, `CustomerID`, `TerritoryID`, `TotalDue`).
* **`Sales.SalesOrderDetail`**: Líneas de detalle (`SalesOrderID`, `ProductID`, `OrderQty`, `UnitPrice`, `LineTotal`).
* **`Production.Product`**: Catálogo maestro (`ProductID`, `Name`, `ProductNumber`, `SafetyStockLevel`, `StandardCost`).
* **`Production.ProductInventory`**: Niveles de existencia (`ProductID`, `LocationID`, `Quantity`).
* **`Sales.SalesTerritory`**: Regiones geográficas (`TerritoryID`, `Name`, `CountryRegionCode`, `Group`).

### 2. Esquema de Eventos (Payload JSON - Kafka)

Cada orden simulada por Python viaja a través del broker con la siguiente estructura:

```json
{
  "event_id": "550e8400-e29b-41d4-a716-446655440000",
  "timestamp": "2026-12-28T18:30:00Z",
  "sales_order_id": 43659,
  "territory_id": 5,
  "customer_id": 29825,
  "items": [
    {
      "product_id": 776,
      "order_qty": 2,
      "unit_price": 2024.99
    }
  ],
  "total_due": 4049.98
}
```

### 3. Modelo Analítico Procesado (Salida Rust -> Angular / Parquet)

Tras pasar por el motor en Rust, los eventos válidos se enriquecen y estructuran bajo el siguiente esquema plano (*Flat Schema*):

| Campo | Tipo de Dato | Origen / Transformación |
| :--- | :--- | :--- |
| `event_timestamp` | `Timestamp (UTC)` | Marca de tiempo del procesamiento. |
| `sales_order_id` | `Int32` | Directo de `SalesOrderHeader`. |
| `territory_name` | `String` | Enriquecido vía caché desde `SalesTerritory`. |
| `region_group` | `String` | Enriquecido vía caché (`North America`, `Europe`, `Pacific`). |
| `product_name` | `String` | Enriquecido vía caché desde `Product`. |
| `quantity` | `Int32` | Validado (`> 0`). |
| `net_revenue` | `Float64` | Calculado: `(UnitPrice - StandardCost) * Quantity`. |
| `is_anomaly` | `Boolean` | Flag: `true` si `total_due > 10000` o `stock < SafetyStockLevel`. |

---

## 📁 Estructura del Repositorio

```text
adventureworks-live-pulse/
├── README.md                   # Documentación general del proyecto
├── docker-compose.yml          # Orquestación de SQL Server, Redpanda y servicios
├── .env.example                # Plantilla de variables de entorno
├── .github/workflows/          # Pipelines CI/CD YAML por proyecto
│   ├── data-generator.yml
│   ├── stream-core.yml
│   └── live-dashboard.yml
├── scripts/                    # Scripts de build, test y deploy (.sh y .ps1)
│   ├── README.md
│   ├── pipeline.sh
│   └── pipeline.ps1
├── data-generator/             # Proyecto en Python (Simulador CDC y Data Chaos)
│   ├── README.md
│   ├── pyproject.toml
│   ├── config.yml
│   ├── docker-compose.yml
│   ├── Dockerfile
│   ├── src/
│   └── tests/
├── stream-core/                # Proyecto en Rust (Consumidor, ETL, WebSockets, Parquet)
│   ├── README.md
│   ├── Cargo.toml
│   ├── config.yml
│   ├── docker-compose.yml
│   ├── Dockerfile
│   └── src/
├── live-dashboard/             # Aplicación en Angular (UI en tiempo real)
│   ├── README.md
│   ├── angular.json
│   ├── package.json
│   ├── config.yml
│   ├── docker-compose.yml
│   ├── Dockerfile
│   └── src/
└── data-lake/                  # Volumen local donde Rust escribe los archivos .parquet
    └── README.md
```

---

## 🚀 Inicio Rápido

1. **Levantar infraestructura base (SQL Server, Redpanda y consola):**
   ```bash
   docker compose up -d sqlserver redpanda redpanda-init redpanda-console
   ```
   *(O levantar todo el stack completo con `docker compose up --build`)*
2. **Iniciar el Core en Rust:**
   ```bash
   cd stream-core && cargo run --release
   ```
3. **Ejecutar el simulador de eventos en Python:**
   ```bash
   cd data-generator && python -m src.producer
   ```
4. **Abrir el dashboard en Angular:**
   ```bash
   cd live-dashboard && npm install && npm start
   ```
