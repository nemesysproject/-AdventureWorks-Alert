use crate::cache::DimensionCache;
use crate::models::{EnrichedEvent, OrderEvent};
use chrono::Utc;

/// Valida, enriquece y evalúa anomalías sobre un `OrderEvent` crudo.
///
/// Devuelve un vector de `EnrichedEvent` (uno por línea de detalle) o un mensaje de error
/// descriptivo para enrutar el registro a la Dead Letter Queue (`dlq`).
pub fn process_order(
    raw_payload: &str,
    cache: &DimensionCache,
    high_value_threshold: f64,
) -> Result<Vec<EnrichedEvent>, String> {
    let event: OrderEvent = serde_json::from_str(raw_payload)
        .map_err(|e| format!("Error de deserialización JSON: {e}"))?;

    if event.items.is_empty() {
        return Err("La orden no contiene ítems".to_string());
    }

    let territory = cache
        .territories
        .get(&event.territory_id)
        .ok_or_else(|| format!("TerritoryID desconocido: {}", event.territory_id))?;

    let mut enriched_list = Vec::with_capacity(event.items.len());
    let now = Utc::now();

    for item in &event.items {
        if item.order_qty <= 0 {
            return Err(format!(
                "Cantidad inválida (order_qty={}) en orden {}",
                item.order_qty, event.sales_order_id
            ));
        }
        if item.unit_price < 0.0 {
            return Err(format!(
                "Precio unitario negativo ({}) en orden {}",
                item.unit_price, event.sales_order_id
            ));
        }

        let mut product = cache
            .products
            .get_mut(&item.product_id)
            .ok_or_else(|| format!("ProductID desconocido: {}", item.product_id))?;

        product.current_stock -= item.order_qty;
        let low_stock = product.current_stock < product.safety_stock_level;
        let net_revenue =
            ((item.unit_price - product.standard_cost) * f64::from(item.order_qty) * 100.0).round()
                / 100.0;
        let is_anomaly = event.total_due > high_value_threshold || low_stock;

        enriched_list.push(EnrichedEvent {
            event_timestamp: now,
            sales_order_id: event.sales_order_id,
            territory_name: territory.name.clone(),
            region_group: territory.region_group.clone(),
            product_name: product.name.clone(),
            quantity: item.order_qty,
            net_revenue,
            is_anomaly,
        });
    }

    Ok(enriched_list)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn enriches_valid_order() {
        let cache = DimensionCache::with_default_seed();
        let raw = r#"{
            "event_id": "550e8400-e29b-41d4-a716-446655440000",
            "timestamp": "2026-12-28T18:30:00Z",
            "sales_order_id": 43659,
            "territory_id": 5,
            "customer_id": 29825,
            "items": [{"product_id": 776, "order_qty": 2, "unit_price": 2024.99}],
            "total_due": 4049.98
        }"#;

        let res = process_order(raw, &cache, 10000.0).expect("Debe procesar orden válida");
        assert_eq!(res.len(), 1);
        assert_eq!(res[0].territory_name, "Southeast");
        assert_eq!(res[0].region_group, "North America");
        assert_eq!(res[0].product_name, "Mountain-100 Black, 42");
        assert_eq!(res[0].quantity, 2);
        assert!(!res[0].is_anomaly);
    }

    #[test]
    fn rejects_negative_quantity_for_dlq() {
        let cache = DimensionCache::with_default_seed();
        let raw = r#"{
            "event_id": "550e8400-e29b-41d4-a716-446655440000",
            "timestamp": "2026-12-28T18:30:00Z",
            "sales_order_id": 43660,
            "territory_id": 5,
            "customer_id": 29825,
            "items": [{"product_id": 776, "order_qty": -3, "unit_price": 2024.99}],
            "total_due": 4049.98
        }"#;

        assert!(process_order(raw, &cache, 10000.0).is_err());
    }

    #[test]
    fn flags_high_value_anomaly() {
        let cache = DimensionCache::with_default_seed();
        let raw = r#"{
            "event_id": "550e8400-e29b-41d4-a716-446655440000",
            "timestamp": "2026-12-28T18:30:00Z",
            "sales_order_id": 43661,
            "territory_id": 7,
            "customer_id": 29825,
            "items": [{"product_id": 776, "order_qty": 6, "unit_price": 2024.99}],
            "total_due": 12149.94
        }"#;

        let res = process_order(raw, &cache, 10000.0).expect("Debe procesar orden válida");
        assert!(res[0].is_anomaly);
    }
}
