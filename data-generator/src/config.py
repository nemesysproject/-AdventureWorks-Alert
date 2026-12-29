"""Carga de configuración desde config.yml con sobrescritura por variables de entorno."""

from __future__ import annotations

import os
from dataclasses import dataclass
from pathlib import Path
from typing import Any

import yaml
from dotenv import load_dotenv

load_dotenv()


@dataclass(frozen=True)
class KafkaConfig:
    bootstrap_servers: str
    topic: str
    client_id: str


@dataclass(frozen=True)
class SqlServerConfig:
    host: str
    port: int
    database: str
    user: str
    password: str
    driver: str
    trust_server_certificate: bool

    @property
    def connection_url(self) -> str:
        trust = "yes" if self.trust_server_certificate else "no"
        driver_encoded = self.driver.replace(" ", "+")
        return (
            f"mssql+pyodbc://{self.user}:{self.password}@{self.host}:{self.port}/"
            f"{self.database}?driver={driver_encoded}&TrustServerCertificate={trust}"
        )


@dataclass(frozen=True)
class SimulationConfig:
    mode: str
    events_per_second: float
    batch_size: int


@dataclass(frozen=True)
class ChaosConfig:
    enabled: bool
    dirty_record_rate: float
    anomaly_spike_rate: float


@dataclass(frozen=True)
class AppConfig:
    kafka: KafkaConfig
    sqlserver: SqlServerConfig
    simulation: SimulationConfig
    chaos: ChaosConfig


def load_config(config_path: str | Path | None = None) -> AppConfig:
    path = Path(config_path) if config_path else Path(__file__).resolve().parent.parent / "config.yml"
    raw: dict[str, Any] = {}
    if path.exists():
        raw = yaml.safe_load(path.read_text(encoding="utf-8")) or {}

    kafka_raw = raw.get("kafka", {})
    sql_raw = raw.get("sqlserver", {})
    sim_raw = raw.get("simulation", {})
    chaos_raw = raw.get("chaos", {})

    return AppConfig(
        kafka=KafkaConfig(
            bootstrap_servers=os.getenv(
                "KAFKA_BOOTSTRAP_SERVERS", kafka_raw.get("bootstrap_servers", "localhost:19092")
            ),
            topic=os.getenv("KAFKA_TOPIC", kafka_raw.get("topic", "orders_stream")),
            client_id=os.getenv("KAFKA_CLIENT_ID", kafka_raw.get("client_id", "aw-data-generator")),
        ),
        sqlserver=SqlServerConfig(
            host=os.getenv("MSSQL_HOST", sql_raw.get("host", "localhost")),
            port=int(os.getenv("MSSQL_PORT", str(sql_raw.get("port", 1433)))),
            database=os.getenv("MSSQL_DATABASE", sql_raw.get("database", "AdventureWorks2025")),
            user=os.getenv("MSSQL_USER", sql_raw.get("user", "sa")),
            password=os.getenv("MSSQL_PASSWORD", os.getenv("MSSQL_SA_PASSWORD", "AdventureWorks2025!")),
            driver=os.getenv("MSSQL_DRIVER", sql_raw.get("driver", "ODBC Driver 18 for SQL Server")),
            trust_server_certificate=bool(sql_raw.get("trust_server_certificate", True)),
        ),
        simulation=SimulationConfig(
            mode=os.getenv("GENERATOR_MODE", sim_raw.get("mode", "synthetic")).lower(),
            events_per_second=float(
                os.getenv("EVENTS_PER_SECOND", str(sim_raw.get("events_per_second", 2.0)))
            ),
            batch_size=int(os.getenv("BATCH_SIZE", str(sim_raw.get("batch_size", 50)))),
        ),
        chaos=ChaosConfig(
            enabled=os.getenv("CHAOS_ENABLED", str(chaos_raw.get("enabled", True))).lower() == "true",
            dirty_record_rate=float(
                os.getenv("CHAOS_RATE", str(chaos_raw.get("dirty_record_rate", 0.10)))
            ),
            anomaly_spike_rate=float(
                os.getenv("ANOMALY_SPIKE_RATE", str(chaos_raw.get("anomaly_spike_rate", 0.15)))
            ),
        ),
    )
