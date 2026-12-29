/**
 * Esquema plano analítico emitido por `stream-core` (Rust) vía WebSockets.
 */
export interface EnrichedEvent {
  event_timestamp: string;
  sales_order_id: number;
  territory_name: string;
  region_group: string;
  product_name: string;
  quantity: number;
  net_revenue: number;
  is_anomaly: boolean;
}
