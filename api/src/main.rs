mod analytics;
mod auth;
mod boot;
mod db;
mod routes;

use anyhow::Context;
use axum::Router;
use lapin::{Connection, ConnectionProperties};
use sqlx::postgres::PgPoolOptions;
use std::net::SocketAddr;
use std::sync::Arc;
use tower_http::cors::CorsLayer;
use tower_http::trace::TraceLayer;
use tracing_subscriber::{layer::SubscriberExt, util::SubscriberInitExt};

#[derive(Clone)]
pub struct AppState {
    pub db: sqlx::PgPool,
    pub mq: Arc<Connection>,
    pub jwt_secret: String,
    pub audit_queue: String,
    pub clickhouse_url: String,
}

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    tracing_subscriber::registry()
        .with(
            tracing_subscriber::EnvFilter::try_from_default_env()
                .unwrap_or_else(|_| "api=info,tower_http=info,sqlx=warn".into()),
        )
        .with(tracing_subscriber::fmt::layer().json())
        .init();

    dotenvy_load();
    boot::enforce_production_config()?;

    let database_url = std::env::var("DATABASE_URL").context("DATABASE_URL required")?;
    let amqp_url = std::env::var("AMQP_URL").context("AMQP_URL required")?;
    let jwt_secret = std::env::var("JWT_SECRET").unwrap_or_else(|_| "dev-secret-change-me".into());
    let audit_queue = std::env::var("AUDIT_QUEUE").unwrap_or_else(|_| "audit.jobs".into());
    let clickhouse_url = std::env::var("CLICKHOUSE_URL")
        .unwrap_or_else(|_| "http://default:clickhouse@localhost:8123".into());
    let listen = std::env::var("API_LISTEN").unwrap_or_else(|_| "0.0.0.0:3000".into());

    let db = PgPoolOptions::new()
        .max_connections(10)
        .connect(&database_url)
        .await
        .context("connect postgres")?;

    sqlx::migrate!("./migrations")
        .run(&db)
        .await
        .context("migrate")?;
    db::seed_users(&db).await?;

    let mq = Connection::connect(&amqp_url, ConnectionProperties::default())
        .await
        .context("connect rabbitmq")?;
    {
        let channel = mq.create_channel().await?;
        channel
            .queue_declare(
                &audit_queue,
                lapin::options::QueueDeclareOptions {
                    durable: true,
                    ..Default::default()
                },
                lapin::types::FieldTable::default(),
            )
            .await?;
    }

    let state = AppState {
        db,
        mq: Arc::new(mq),
        jwt_secret,
        audit_queue,
        clickhouse_url,
    };

    let app = Router::new()
        .merge(routes::router())
        .layer(CorsLayer::permissive())
        .layer(TraceLayer::new_for_http())
        .with_state(state);

    let addr: SocketAddr = listen.parse().context("API_LISTEN")?;
    tracing::info!(%addr, "api listening");
    let listener = tokio::net::TcpListener::bind(addr).await?;
    axum::serve(listener, app).await?;
    Ok(())
}

fn dotenvy_load() {
    let _ = dotenvy::dotenv();
}
