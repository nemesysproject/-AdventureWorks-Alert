use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

/// Línea de detalle dentro del evento JSON recibido desde Kafka.
#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct OrderItem {
    pub product_id: i32,
    pub order_qty: i32,
    pub unit_price: f64,
}

/// Evento crudo publicado por `data-generator` en `orders_stream`.
#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct OrderEvent {
    pub event_id: Uuid,
    pub timestamp: DateTime<Utc>,
    pub sales_order_id: i32,
    pub territory_id: i32,
    pub customer_id: i32,
    pub items: Vec<OrderItem>,
    pub total_due: f64,
}

/// Esquema plano analítico emitido hacia Angular (WebSockets) y Apache Parquet.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EnrichedEvent {
    pub event_timestamp: DateTime<Utc>,
    pub sales_order_id: i32,
    pub territory_name: String,
    pub region_group: String,
    pub product_name: String,
    pub quantity: i32,
    pub net_revenue: f64,
    pub is_anomaly: bool,
}

/// Envoltorio de error enviado al topic de cuarentena (`dlq`).
#[derive(Debug, Clone, Serialize)]
pub struct DlqRecord {
    pub failed_at: DateTime<Utc>,
    pub reason: String,
    pub raw_payload: String,
}
