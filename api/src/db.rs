use anyhow::Context;
use sqlx::PgPool;

pub async fn seed_users(db: &PgPool) -> anyhow::Result<()> {
    let supervisor_hash = bcrypt::hash(
        std::env::var("SEED_SUPERVISOR_PASSWORD").unwrap_or_else(|_| "supervisor".into()),
        bcrypt::DEFAULT_COST,
    )?;
    let agent_hash = bcrypt::hash(
        std::env::var("SEED_AGENT_PASSWORD").unwrap_or_else(|_| "agent".into()),
        bcrypt::DEFAULT_COST,
    )?;

    sqlx::query(
        r#"
        INSERT INTO users (username, password_hash, role, agent_id)
        VALUES ($1, $2, 'supervisor', NULL)
        ON CONFLICT (username) DO NOTHING
        "#,
    )
    .bind(std::env::var("SEED_SUPERVISOR_USER").unwrap_or_else(|_| "supervisor".into()))
    .bind(supervisor_hash)
    .execute(db)
    .await
    .context("seed supervisor")?;

    sqlx::query(
        r#"
        INSERT INTO users (username, password_hash, role, agent_id)
        VALUES ($1, $2, 'agent', $3)
        ON CONFLICT (username) DO NOTHING
        "#,
    )
    .bind(std::env::var("SEED_AGENT_USER").unwrap_or_else(|_| "agent".into()))
    .bind(agent_hash)
    .bind(std::env::var("SEED_AGENT_ID").unwrap_or_else(|_| "A-01".into()))
    .execute(db)
    .await
    .context("seed agent")?;

    Ok(())
}
