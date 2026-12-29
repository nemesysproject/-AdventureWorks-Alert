"""Pruebas unitarias para el esquema de eventos y Data Chaos."""

from __future__ import annotations

import json

from src.chaos import maybe_corrupt_payload
from src.models import OrderEvent, OrderItem


def test_order_event_serialization() -> None:
    event = OrderEvent(
        sales_order_id=43659,
        territory_id=5,
        customer_id=29825,
        items=[OrderItem(product_id=776, order_qty=2, unit_price=2024.99)],
        total_due=4049.98,
    )
    data = json.loads(event.to_kafka_json())
    assert data["sales_order_id"] == 43659
    assert data["territory_id"] == 5
    assert len(data["items"]) == 1
    assert data["items"][0]["product_id"] == 776


def test_chaos_disabled_returns_clean_payload() -> None:
    event = OrderEvent(
        sales_order_id=43660,
        territory_id=1,
        customer_id=11001,
        items=[OrderItem(product_id=707, order_qty=1, unit_price=34.99)],
        total_due=34.99,
    )
    payload, is_dirty = maybe_corrupt_payload(event, dirty_rate=0.0)
    assert is_dirty is False
    assert json.loads(payload)["sales_order_id"] == 43660
