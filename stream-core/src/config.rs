use anyhow::Result;
use serde::Deserialize;
use std::{env, fs, path::Path};

#[derive(Debug, Clone, Deserialize)]
pub struct KafkaSettings {
    pub brokers: String,
    pub group_id: String,
    pub input_topic: String,
    pub dlq_topic: String,
}

#[derive(Debug, Clone, Deserialize)]
pub struct WebSocketSettings {
    pub bind_addr: String,
    pub broadcast_capacity: usize,
}

#[derive(Debug, Clone, Deserialize)]
pub struct ParquetSettings {
    pub output_dir: String,
    pub batch_size: usize,
    pub flush_interval_secs: u64,
}

#[derive(Debug, Clone, Deserialize)]
pub struct AnomalySettings {
    pub high_value_threshold: f64,
}

#[derive(Debug, Clone, Deserialize)]
pub struct AppConfig {
    pub kafka: KafkaSettings,
    pub websocket: WebSocketSettings,
    pub parquet: ParquetSettings,
    pub anomaly: AnomalySettings,
}

impl AppConfig {
    pub fn load() -> Result<Self> {
        let path = Path::new("config.yml");
        let mut cfg: AppConfig = if path.exists() {
            let content = fs::read_to_string(path)?;
            serde_yaml::from_str(&content)?
        } else {
            AppConfig {
                kafka: KafkaSettings {
                    brokers: "localhost:19092".into(),
                    group_id: "aw-stream-core-group".into(),
                    input_topic: "orders_stream".into(),
                    dlq_topic: "dlq".into(),
                },
                websocket: WebSocketSettings {
                    bind_addr: "0.0.0.0:3000".into(),
                    broadcast_capacity: 1024,
                },
                parquet: ParquetSettings {
                    output_dir: "../data-lake".into(),
                    batch_size: 100,
                    flush_interval_secs: 15,
                },
                anomaly: AnomalySettings {
                    high_value_threshold: 10000.0,
                },
            }
        };

        if let Ok(v) = env::var("KAFKA_BROKERS") {
            cfg.kafka.brokers = v;
        }
        if let Ok(v) = env::var("KAFKA_GROUP_ID") {
            cfg.kafka.group_id = v;
        }
        if let Ok(v) = env::var("KAFKA_INPUT_TOPIC") {
            cfg.kafka.input_topic = v;
        }
        if let Ok(v) = env::var("KAFKA_DLQ_TOPIC") {
            cfg.kafka.dlq_topic = v;
        }
        if let Ok(v) = env::var("WS_BIND_ADDR") {
            cfg.websocket.bind_addr = v;
        }
        if let Ok(v) = env::var("PARQUET_OUTPUT_DIR") {
            cfg.parquet.output_dir = v;
        }

        Ok(cfg)
    }
}
