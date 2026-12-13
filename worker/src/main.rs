use anyhow::Context;
use futures_util::StreamExt;
use lapin::options::{
    BasicAckOptions, BasicConsumeOptions, BasicPublishOptions, QueueDeclareOptions,
};
use lapin::{types::FieldTable, BasicProperties, Connection, ConnectionProperties, Consumer};
use shared::AuditJob;
use sqlx::postgres::PgPoolOptions;
use std::time::Duration;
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
    channel
        .basic_qos(2, lapin::options::BasicQosOptions::default())
        .await
        .context("prefetch")?;

    let mut consumer: Consumer = channel
        .basic_consume(
            &audit_queue,
            "audit-worker",
            BasicConsumeOptions::default(),
            FieldTable::default(),
        )
        .await?;

    tracing::info!(queue = %audit_queue, prefetch = 2, "worker consuming");

    let mut tick = tokio::time::interval(Duration::from_secs(15));
    tick.set_missed_tick_behavior(tokio::time::MissedTickBehavior::Skip);

    loop {
        tokio::select! {
            _ = tick.tick() => {
                if let Err(err) = republish_due(&db, &channel, &audit_queue).await {
                    tracing::error!(error = %err, "republish due calls");
                }
            }
            next = consumer.next() => {
                let Some(delivery) = next else { break };
                let delivery = delivery.context("consumer")?;
                let job: AuditJob = match serde_json::from_slice(&delivery.data) {
                    Ok(job) => job,
                    Err(err) => {
                        tracing::error!(%err, "invalid job payload");
                        delivery.ack(BasicAckOptions::default()).await.context("ack bad job")?;
                        continue;
                    }
                };
                if let Err(err) = audit::process_call(&db, &job.call_id).await {
                    tracing::error!(call_id = %job.call_id, error = %err, "audit could not be recorded");
                    let recovered = sqlx::query(
                        r#"
                        UPDATE calls
                        SET status = 'pending', next_attempt_at = NOW(), processing_started_at = NULL
                        WHERE call_id = $1 AND status = 'processing'
                        "#,
                    )
                    .bind(&job.call_id)
                    .execute(&db)
                    .await;
                    if recovered.is_err() {
                        delivery
                            .nack(lapin::options::BasicNackOptions {
                                requeue: true,
                                ..Default::default()
                            })
                            .await
                            .context("nack job")?;
                        continue;
                    }
                }
                delivery.ack(BasicAckOptions::default()).await.context("ack job")?;
            }
        }
    }

    Ok(())
}

async fn republish_due(
    db: &sqlx::PgPool,
    channel: &lapin::Channel,
    queue: &str,
) -> anyhow::Result<()> {
    audit::reclaim_stale_processing(db).await?;
    for call_id in audit::due_call_ids(db).await? {
        let payload = serde_json::to_vec(&AuditJob { call_id })?;
        channel
            .basic_publish(
                "",
                queue,
                BasicPublishOptions::default(),
                &payload,
                BasicProperties::default().with_delivery_mode(2),
            )
            .await?
            .await?;
    }
    Ok(())
}
