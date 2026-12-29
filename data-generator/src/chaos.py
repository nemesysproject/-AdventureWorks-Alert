"""Inyección controlada de Data Chaos y anomalías para probar DLQ y alertas."""

from __future__ import annotations

import json
import random

from src.models import OrderEvent


def maybe_corrupt_payload(event: OrderEvent, dirty_rate: float) -> tuple[str, bool]:
    """Devuelve (payload_json, is_dirty).

    Cuando se dispara el caos, genera uno de varios fallos típicos:
    - Cantidad negativa o cero (falla validación `quantity > 0`)
    - JSON truncado / corrupto (falla deserialización Serde)
    - Producto inexistente o campos faltantes
    """
    if random.random() >= dirty_rate:
        return event.to_kafka_json(), False

    corruption_type = random.choice(["negative_qty", "malformed_json", "missing_items", "unknown_product"])
    payload = json.loads(event.to_kafka_json())

    if corruption_type == "negative_qty" and payload["items"]:
        payload["items"][0]["order_qty"] = -abs(payload["items"][0]["order_qty"] or 1)
        return json.dumps(payload), True

    if corruption_type == "malformed_json":
        return '{"event_id": "corrupted-json", "sales_order_id": ', True

    if corruption_type == "missing_items":
        payload["items"] = []
        return json.dumps(payload), True

    # unknown_product
    if payload["items"]:
        payload["items"][0]["product_id"] = 999999
    return json.dumps(payload), True
