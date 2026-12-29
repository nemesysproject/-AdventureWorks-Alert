"""Productor Kafka / Simulador CDC para AdventureWorks Live Pulse."""

from __future__ import annotations

import logging
import random
import time
from collections.abc import Iterator
from datetime import datetime, timezone

from confluent_kafka import Producer
from sqlalchemy import create_engine, text

from src.chaos import maybe_corrupt_payload
from src.config import AppConfig, load_config
from src.models import OrderEvent, OrderItem

logging.basicConfig(
    level=logging.INFO,
    format="%(asctime)s [%(levelname)s] %(name)s - %(message)s",
)
logger = logging.getLogger("aw.producer")

# Catálogo sintético alineado con las dimensiones cacheadas en stream-core
SAMPLE_PRODUCTS: list[tuple[int, float]] = [
    (776, 2024.99),  # Mountain-100 Black, 42
    (777, 2039.99),  # Mountain-100 Black, 44
    (778, 2024.99),  # Mountain-100 Black, 48
    (707, 34.99),    # Sport-100 Helmet, Red
    (708, 34.99),    # Sport-100 Helmet, Black
    (711, 34.99),    # Sport-100 Helmet, Blue
    (749, 3578.27),  # Road-150 Red, 62
    (750, 3578.27),  # Road-150 Red, 44
    (771, 3399.99),  # Mountain-100 Silver, 38
    (870, 4.99),     # Water Bottle - 30 oz.
]

SAMPLE_TERRITORIES: list[int] = [1, 2, 3, 4, 5, 6, 7, 8, 9, 10]


def synthetic_order_stream(anomaly_spike_rate: float) -> Iterator[OrderEvent]:
    """Genera órdenes sintéticas compatibles con el esquema AdventureWorks2025."""
    order_id = 43659
    while True:
        item_count = random.randint(1, 3)
        items: list[OrderItem] = []
        spike = random.random() < anomaly_spike_rate

        for _ in range(item_count):
            product_id, unit_price = random.choice(SAMPLE_PRODUCTS)
            qty = random.randint(5, 10) if spike else random.randint(1, 3)
            items.append(OrderItem(product_id=product_id, order_qty=qty, unit_price=unit_price))

        total_due = round(sum(i.order_qty * i.unit_price for i in items), 2)
        yield OrderEvent(
            timestamp=datetime.now(timezone.utc),
            sales_order_id=order_id,
            territory_id=random.choice(SAMPLE_TERRITORIES),
            customer_id=random.randint(11000, 30118),
            items=items,
            total_due=total_due,
        )
        order_id += 1


def sqlserver_order_stream(cfg: AppConfig) -> Iterator[OrderEvent]:
    """Extrae órdenes reales desde AdventureWorks2025 simulando un flujo CDC."""
    engine = create_engine(cfg.sqlserver.connection_url, pool_pre_ping=True)
    query = text(
        """
        SELECT TOP (:batch_size)
            h.SalesOrderID,
            h.TerritoryID,
            h.CustomerID,
            h.TotalDue,
            d.ProductID,
            d.OrderQty,
            d.UnitPrice
        FROM Sales.SalesOrderHeader h
        INNER JOIN Sales.SalesOrderDetail d ON h.SalesOrderID = d.SalesOrderID
        WHERE h.SalesOrderID > :last_id
        ORDER BY h.SalesOrderID ASC
        """
    )

    last_id = 0
    while True:
        with engine.connect() as conn:
            rows = conn.execute(
                query, {"batch_size": cfg.simulation.batch_size, "last_id": last_id}
            ).fetchall()

        if not rows:
            logger.info("Fin de órdenes en AdventureWorks2025; reiniciando cursor CDC.")
            last_id = 0
            time.sleep(2.0)
            continue

        grouped: dict[int, dict] = {}
        for row in rows:
            soid = int(row.SalesOrderID)
            last_id = max(last_id, soid)
            entry = grouped.setdefault(
                soid,
                {
                    "territory_id": int(row.TerritoryID or 1),
                    "customer_id": int(row.CustomerID),
                    "total_due": float(row.TotalDue),
                    "items": [],
                },
            )
            entry["items"].append(
                OrderItem(
                    product_id=int(row.ProductID),
                    order_qty=int(row.OrderQty),
                    unit_price=float(row.UnitPrice),
                )
            )

        for soid, data in grouped.items():
            yield OrderEvent(
                timestamp=datetime.now(timezone.utc),
                sales_order_id=soid,
                territory_id=data["territory_id"],
                customer_id=data["customer_id"],
                items=data["items"],
                total_due=round(data["total_due"], 2),
            )


def _delivery_report(err, msg) -> None:
    if err is not None:
        logger.error("Error entregando mensaje a Kafka: %s", err)
    else:
        logger.debug("Publicado en %s [%d] offset=%d", msg.topic(), msg.partition(), msg.offset())


def main() -> None:
    cfg = load_config()
    logger.info(
        "Iniciando AdventureWorks Data Generator | mode=%s | broker=%s | topic=%s",
        cfg.simulation.mode,
        cfg.kafka.bootstrap_servers,
        cfg.kafka.topic,
    )

    producer = Producer(
        {
            "bootstrap.servers": cfg.kafka.bootstrap_servers,
            "client.id": cfg.kafka.client_id,
        }
    )

    stream = (
        sqlserver_order_stream(cfg)
        if cfg.simulation.mode == "sqlserver"
        else synthetic_order_stream(cfg.chaos.anomaly_spike_rate)
    )
    sleep_interval = 1.0 / max(cfg.simulation.events_per_second, 0.1)

    try:
        for event in stream:
            if cfg.chaos.enabled:
                payload, is_dirty = maybe_corrupt_payload(event, cfg.chaos.dirty_record_rate)
            else:
                payload, is_dirty = event.to_kafka_json(), False

            producer.produce(
                topic=cfg.kafka.topic,
                key=str(event.sales_order_id).encode("utf-8"),
                value=payload.encode("utf-8"),
                callback=_delivery_report,
            )
            producer.poll(0)

            logger.info(
                "Evento emitido | order=%d | total=%.2f | dirty=%s",
                event.sales_order_id,
                event.total_due,
                is_dirty,
            )
            time.sleep(sleep_interval)
    except KeyboardInterrupt:
        logger.info("Deteniendo productor por señal del usuario...")
    finally:
        producer.flush(5.0)


if __name__ == "__main__":
    main()
