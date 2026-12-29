"""Esquema de eventos JSON publicados en el topic de Kafka (orders_stream)."""

from __future__ import annotations

from datetime import datetime, timezone
from uuid import UUID, uuid4

from pydantic import BaseModel, Field


class OrderItem(BaseModel):
    product_id: int
    order_qty: int
    unit_price: float


class OrderEvent(BaseModel):
    event_id: UUID = Field(default_factory=uuid4)
    timestamp: datetime = Field(default_factory=lambda: datetime.now(timezone.utc))
    sales_order_id: int
    territory_id: int
    customer_id: int
    items: list[OrderItem]
    total_due: float

    def to_kafka_json(self) -> str:
        return self.model_dump_json()
