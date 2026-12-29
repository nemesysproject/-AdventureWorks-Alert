mod cache;
mod config;
mod models;
mod parquet_writer;
mod processor;
mod ws_server;

use crate::cache::DimensionCache;
use crate::config::AppConfig;
use crate::models::{DlqRecord, EnrichedEvent};
use crate::parquet_writer::write_parquet_batch;
use crate::processor::process_order;
use crate::ws_server::build_router;
use anyhow::Result;
use chrono::Utc;
use rdkafka::config::ClientConfig;
use rdkafka::consumer::{Consumer, StreamConsumer};
use rdkafka::message::Message;
use rdkafka::producer::{FutureProducer, FutureRecord};
use std::path::PathBuf;
use std::sync::Arc;
use std::time::Duration;
use tokio::net::TcpListener;
use tokio::sync::{broadcast, mpsc};
use tracing::{error, info, warn};

#[tokio::main]
async fn main() -> Result<()> {
    tracing_subscriber::fmt()
        .with_env_filter(
            tracing_subscriber::EnvFilter::try_from_default_env()
                .unwrap_or_else(|_| tracing_subscriber::EnvFilter::new("info")),
        )
        .init();

    let cfg = AppConfig::load()?;
    info!(
        "Iniciando AdventureWorks Stream Core | brokers={} | topic={}",
        cfg.kafka.brokers, cfg.kafka.input_topic
    );

    let cache = Arc::new(DimensionCache::with_default_seed());
    let (ws_tx, _) = broadcast::channel::<EnrichedEvent>(cfg.websocket.broadcast_capacity);
    let (parquet_tx, mut parquet_rx) = mpsc::channel::<EnrichedEvent>(4096);

    // Tarea de escritura batch a Apache Parquet
    let parquet_dir = PathBuf::from(&cfg.parquet.output_dir);
    let batch_size = cfg.parquet.batch_size;
    let flush_secs = cfg.parquet.flush_interval_secs;
    tokio::spawn(async move {
        let mut buffer: Vec<EnrichedEvent> = Vec::with_capacity(batch_size);
        let mut ticker = tokio::time::interval(Duration::from_secs(flush_secs));
        loop {
            tokio::select! {
                maybe_ev = parquet_rx.recv() => {
                    match maybe_ev {
                        Some(ev) => {
                            buffer.push(ev);
                            if buffer.len() >= batch_size {
                                flush_parquet(&mut buffer, &parquet_dir);
                            }
                        }
                        None => break,
                    }
                }
                _ = ticker.tick() => {
                    if !buffer.is_empty() {
                        flush_parquet(&mut buffer, &parquet_dir);
                    }
                }
            }
        }
    });

    // Servidor HTTP + WebSocket (Axum)
    let router = build_router(ws_tx.clone());
    let bind_addr = cfg.websocket.bind_addr.clone();
    tokio::spawn(async move {
        match TcpListener::bind(&bind_addr).await {
            Ok(listener) => {
                info!("Servidor WebSocket escuchando en ws://{bind_addr}/ws/events");
                if let Err(err) = axum::serve(listener, router).await {
                    error!("Error en servidor Axum: {err}");
                }
            }
            Err(err) => error!("No se pudo enlazar {bind_addr}: {err}"),
        }
    });

    // Consumidor Kafka + Productor DLQ
    let consumer: StreamConsumer = ClientConfig::new()
        .set("bootstrap.servers", &cfg.kafka.brokers)
        .set("group.id", &cfg.kafka.group_id)
        .set("auto.offset.reset", "earliest")
        .set("enable.auto.commit", "true")
        .create()?;

    let dlq_producer: FutureProducer = ClientConfig::new()
        .set("bootstrap.servers", &cfg.kafka.brokers)
        .create()?;

    consumer.subscribe(&[&cfg.kafka.input_topic])?;
    info!("Suscrito al topic '{}'. Esperando eventos...", cfg.kafka.input_topic);

    loop {
        match consumer.recv().await {
            Err(err) => warn!("Error leyendo desde Kafka: {err}"),
            Ok(msg) => {
                let raw_payload = match msg.payload_view::<str>() {
                    Some(Ok(text)) => text,
                    Some(Err(err)) => {
                        send_to_dlq(&dlq_producer, &cfg.kafka.dlq_topic, "", &format!("UTF-8 inválido: {err}")).await;
                        continue;
                    }
                    None => {
                        send_to_dlq(&dlq_producer, &cfg.kafka.dlq_topic, "", "Payload vacío").await;
                        continue;
                    }
                };

                match process_order(raw_payload, &cache, cfg.anomaly.high_value_threshold) {
                    Ok(events) => {
                        for ev in events {
                            let _ = ws_tx.send(ev.clone());
                            if let Err(err) = parquet_tx.send(ev).await {
                                warn!("Error enviando evento al buffer Parquet: {err}");
                            }
                        }
                    }
                    Err(reason) => {
                        warn!("Registro sucio enviado a DLQ: {reason}");
                        send_to_dlq(&dlq_producer, &cfg.kafka.dlq_topic, raw_payload, &reason).await;
                    }
                }
            }
        }
    }
}

fn flush_parquet(buffer: &mut Vec<EnrichedEvent>, output_dir: &PathBuf) {
    match write_parquet_batch(buffer, output_dir) {
        Ok(path) => info!("Lote de {} eventos persistido en {:?}", buffer.len(), path),
        Err(err) => error!("Error escribiendo archivo Parquet: {err}"),
    }
    buffer.clear();
}

async fn send_to_dlq(producer: &FutureProducer, topic: &str, raw_payload: &str, reason: &str) {
    let record = DlqRecord {
        failed_at: Utc::now(),
        reason: reason.to_string(),
        raw_payload: raw_payload.to_string(),
    };
    if let Ok(json) = serde_json::to_string(&record) {
        let _ = producer
            .send(
                FutureRecord::to(topic).payload(&json).key("dlq"),
                Duration::from_secs(2),
            )
            .await;
    }
}
