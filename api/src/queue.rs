use anyhow::{Context, Result};
use shared::{AUDIT_JOBS_GROUP, AUDIT_JOBS_MAXLEN, AUDIT_JOBS_STREAM};
use uuid::Uuid;

pub async fn connect(redis_url: &str) -> Result<redis::Client> {
    redis::Client::open(redis_url).context("open redis")
}

pub async fn ensure_group(client: &redis::Client) -> Result<()> {
    let mut conn = client
        .get_multiplexed_async_connection()
        .await
        .context("redis connection")?;
    let created: Result<String, redis::RedisError> = redis::cmd("XGROUP")
        .arg("CREATE")
        .arg(AUDIT_JOBS_STREAM)
        .arg(AUDIT_JOBS_GROUP)
        .arg("0")
        .arg("MKSTREAM")
        .query_async(&mut conn)
        .await;
    if let Err(err) = created {
        if !err.to_string().contains("BUSYGROUP") {
            return Err(err).context("create consumer group");
        }
    }
    Ok(())
}

pub async fn publish_job(client: &redis::Client, audit_id: Uuid) -> Result<String> {
    let mut conn = client
        .get_multiplexed_async_connection()
        .await
        .context("redis connection")?;
    let id: String = redis::cmd("XADD")
        .arg(AUDIT_JOBS_STREAM)
        .arg("MAXLEN")
        .arg("~")
        .arg(AUDIT_JOBS_MAXLEN)
        .arg("*")
        .arg("audit_id")
        .arg(audit_id.to_string())
        .query_async(&mut conn)
        .await
        .context("publish audit job")?;
    Ok(id)
}
