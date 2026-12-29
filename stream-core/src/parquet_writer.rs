use crate::models::EnrichedEvent;
use anyhow::Result;
use arrow::array::{BooleanArray, Float64Array, Int32Array, StringArray, TimestampMillisecondArray};
use arrow::datatypes::{DataType, Field, Schema, TimeUnit};
use arrow::record_batch::RecordBatch;
use chrono::Utc;
use parquet::arrow::ArrowWriter;
use parquet::file::properties::WriterProperties;
use std::fs::{self, File};
use std::path::{Path, PathBuf};
use std::sync::Arc;
use uuid::Uuid;

/// Persiste un lote de `EnrichedEvent` en formato columnar Apache Parquet dentro de `output_dir`.
pub fn write_parquet_batch(events: &[EnrichedEvent], output_dir: &Path) -> Result<PathBuf> {
    fs::create_dir_all(output_dir)?;

    let schema = Arc::new(Schema::new(vec![
        Field::new(
            "event_timestamp",
            DataType::Timestamp(TimeUnit::Millisecond, Some("UTC".into())),
            false,
        ),
        Field::new("sales_order_id", DataType::Int32, false),
        Field::new("territory_name", DataType::Utf8, false),
        Field::new("region_group", DataType::Utf8, false),
        Field::new("product_name", DataType::Utf8, false),
        Field::new("quantity", DataType::Int32, false),
        Field::new("net_revenue", DataType::Float64, false),
        Field::new("is_anomaly", DataType::Boolean, false),
    ]));

    let timestamps: Vec<i64> = events
        .iter()
        .map(|e| e.event_timestamp.timestamp_millis())
        .collect();
    let order_ids: Vec<i32> = events.iter().map(|e| e.sales_order_id).collect();
    let territories: Vec<&str> = events.iter().map(|e| e.territory_name.as_str()).collect();
    let regions: Vec<&str> = events.iter().map(|e| e.region_group.as_str()).collect();
    let products: Vec<&str> = events.iter().map(|e| e.product_name.as_str()).collect();
    let quantities: Vec<i32> = events.iter().map(|e| e.quantity).collect();
    let revenues: Vec<f64> = events.iter().map(|e| e.net_revenue).collect();
    let anomalies: Vec<bool> = events.iter().map(|e| e.is_anomaly).collect();

    let batch = RecordBatch::try_new(
        schema.clone(),
        vec![
            Arc::new(TimestampMillisecondArray::from(timestamps).with_timezone("UTC")),
            Arc::new(Int32Array::from(order_ids)),
            Arc::new(StringArray::from(territories)),
            Arc::new(StringArray::from(regions)),
            Arc::new(StringArray::from(products)),
            Arc::new(Int32Array::from(quantities)),
            Arc::new(Float64Array::from(revenues)),
            Arc::new(BooleanArray::from(anomalies)),
        ],
    )?;

    let filename = format!(
        "orders_{}_{}.parquet",
        Utc::now().format("%Y%m%d_%H%M%S"),
        &Uuid::new_v4().to_string()[..8]
    );
    let file_path = output_dir.join(filename);
    let file = File::create(&file_path)?;

    let props = WriterProperties::builder().build();
    let mut writer = ArrowWriter::try_new(file, schema, Some(props))?;
    writer.write(&batch)?;
    writer.close()?;

    Ok(file_path)
}
