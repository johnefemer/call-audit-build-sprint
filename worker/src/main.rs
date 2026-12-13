use anyhow::Context;
use futures_util::StreamExt;
use lapin::{options::*, types::FieldTable, Connection, ConnectionProperties, Consumer};
use shared::AuditJob;
use sqlx::postgres::PgPoolOptions;
use tracing_subscriber::{layer::SubscriberExt, util::SubscriberInitExt};
use worker::{audit, clickhouse};

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    tracing_subscriber::registry()
        .with(
            tracing_subscriber::EnvFilter::try_from_default_env()
                .unwrap_or_else(|_| "worker=info,sqlx=warn".into()),
        )
        .with(tracing_subscriber::fmt::layer().json())
        .init();
    let _ = dotenvy::dotenv();

    let database_url = std::env::var("DATABASE_URL").context("DATABASE_URL")?;
    let amqp_url = std::env::var("AMQP_URL").context("AMQP_URL")?;
    let audit_queue = std::env::var("AUDIT_QUEUE").unwrap_or_else(|_| "audit.jobs".into());

    let db = PgPoolOptions::new()
        .max_connections(5)
        .connect(&database_url)
        .await?;

    clickhouse::ensure_schema().await?;

    let conn = Connection::connect(&amqp_url, ConnectionProperties::default()).await?;
    let channel = conn.create_channel().await?;
    channel
        .queue_declare(
            &audit_queue,
            QueueDeclareOptions {
                durable: true,
                ..Default::default()
            },
            FieldTable::default(),
        )
        .await?;

    let mut consumer: Consumer = channel
        .basic_consume(
            &audit_queue,
            "audit-worker",
            BasicConsumeOptions::default(),
            FieldTable::default(),
        )
        .await?;

    tracing::info!(queue = %audit_queue, "worker consuming");

    while let Some(delivery) = consumer.next().await {
        let delivery = delivery.context("consumer")?;
        let job: AuditJob = match serde_json::from_slice(&delivery.data) {
            Ok(j) => j,
            Err(err) => {
                tracing::error!(%err, "invalid job payload");
                delivery
                    .ack(BasicAckOptions::default())
                    .await
                    .context("ack bad job")?;
                continue;
            }
        };

        match audit::process_call(&db, &job.call_id).await {
            Ok(()) => {
                delivery.ack(BasicAckOptions::default()).await?;
            }
            Err(err) => {
                tracing::error!(call_id = %job.call_id, error = %err, "audit failed");
                let _ = sqlx::query("UPDATE calls SET status = 'failed' WHERE call_id = $1")
                    .bind(&job.call_id)
                    .execute(&db)
                    .await;
                delivery
                    .nack(BasicNackOptions {
                        requeue: false,
                        ..Default::default()
                    })
                    .await?;
            }
        }
    }

    Ok(())
}
