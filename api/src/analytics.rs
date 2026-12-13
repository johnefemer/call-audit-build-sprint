use anyhow::Context;
use serde_json::Value;

#[cfg(test)]
const PERSONAL_COLUMNS: [&str; 6] = [
    "transcript",
    "note",
    "phone",
    "reason",
    "customer_id",
    "card",
];

/// Latest verdict per call and checklist item. Facts never include transcript text.
fn latest_facts(scoped: bool) -> String {
    let filter = if scoped {
        "WHERE agent_id = {agent:String}"
    } else {
        ""
    };
    format!(
        r#"SELECT call_id, agent_id, day, checklist_item, argMax(verdict, recorded_at) AS verdict
FROM audit_facts
{filter}
GROUP BY call_id, agent_id, day, checklist_item"#
    )
}

pub fn item_pass_rate_sql(scoped: bool) -> String {
    format!(
        r#"SELECT checklist_item, countIf(verdict = 'pass') / nullIf(count(), 0) AS pass_rate
FROM (
{facts}
)
GROUP BY checklist_item
ORDER BY checklist_item
FORMAT JSON"#,
        facts = latest_facts(scoped)
    )
}

pub fn agent_pass_rate_sql(scoped: bool) -> String {
    format!(
        r#"SELECT agent_id, countIf(verdict = 'pass') / nullIf(count(), 0) AS pass_rate
FROM (
{facts}
)
GROUP BY agent_id
ORDER BY agent_id
FORMAT JSON"#,
        facts = latest_facts(scoped)
    )
}

pub fn day_pass_rate_sql(scoped: bool) -> String {
    format!(
        r#"SELECT day, countIf(verdict = 'pass') / nullIf(count(), 0) AS pass_rate
FROM (
{facts}
)
GROUP BY day
ORDER BY day
FORMAT JSON"#,
        facts = latest_facts(scoped)
    )
}

pub fn avg_call_score_sql(scoped: bool) -> String {
    format!(
        r#"SELECT avg(score) AS avg_call_score
FROM (
    SELECT countIf(verdict = 'pass') / nullIf(countIf(verdict != 'not_applicable'), 0) AS score
    FROM (
{facts}
    )
    GROUP BY call_id
)
FORMAT JSON"#,
        facts = latest_facts(scoped)
    )
}

#[cfg(test)]
pub fn queries_omit_personal_data(scoped: bool) -> bool {
    [
        item_pass_rate_sql(scoped),
        agent_pass_rate_sql(scoped),
        day_pass_rate_sql(scoped),
        avg_call_score_sql(scoped),
    ]
    .iter()
    .all(|sql| {
        let lower = sql.to_lowercase();
        PERSONAL_COLUMNS
            .iter()
            .all(|column| !lower.contains(column))
    })
}

pub async fn summary(url: &str, agent_id: Option<&str>) -> anyhow::Result<Value> {
    let scoped = agent_id.is_some();
    let by_item = ch_rows(url, &item_pass_rate_sql(scoped), agent_id).await?;
    let by_agent = ch_rows(url, &agent_pass_rate_sql(scoped), agent_id).await?;
    let by_day = ch_rows(url, &day_pass_rate_sql(scoped), agent_id).await?;
    let score_rows = ch_rows(url, &avg_call_score_sql(scoped), agent_id).await?;
    let avg_call_score = score_rows
        .first()
        .and_then(|row| row.get("avg_call_score"))
        .and_then(json_f64);

    Ok(serde_json::json!({
        "by_item": by_item.iter().map(|row| serde_json::json!({
            "checklist_item": row.get("checklist_item").and_then(|v| v.as_str()).unwrap_or(""),
            "pass_rate": row.get("pass_rate").and_then(json_f64),
        })).collect::<Vec<_>>(),
        "by_agent": by_agent.iter().map(|row| serde_json::json!({
            "agent_id": row.get("agent_id").and_then(|v| v.as_str()).unwrap_or(""),
            "pass_rate": row.get("pass_rate").and_then(json_f64),
        })).collect::<Vec<_>>(),
        "by_day": by_day.iter().map(|row| serde_json::json!({
            "day": row.get("day").and_then(|v| v.as_str()).unwrap_or(""),
            "pass_rate": row.get("pass_rate").and_then(json_f64),
        })).collect::<Vec<_>>(),
        "avg_call_score": avg_call_score,
        "timezone": "Asia/Dhaka",
        "source": "clickhouse",
    }))
}

fn json_f64(value: &Value) -> Option<f64> {
    match value {
        Value::Number(number) => number.as_f64().filter(|rate| rate.is_finite()),
        Value::String(text) => text.parse::<f64>().ok().filter(|rate| rate.is_finite()),
        _ => None,
    }
}

async fn ch_rows(url: &str, sql: &str, agent_id: Option<&str>) -> anyhow::Result<Vec<Value>> {
    let client = reqwest::Client::builder()
        .timeout(std::time::Duration::from_secs(10))
        .build()
        .context("clickhouse client")?;
    let mut request = client.post(url).body(sql.to_string());
    if let Some(agent_id) = agent_id {
        request = request.query(&[("param_agent", agent_id)]);
    }
    let response = request.send().await.context("clickhouse request")?;
    if !response.status().is_success() {
        let status = response.status();
        let body = response.text().await.unwrap_or_default();
        anyhow::bail!("clickhouse status {status}: {body}");
    }
    let parsed: Value = response.json().await.context("clickhouse json")?;
    Ok(parsed
        .get("data")
        .and_then(|data| data.as_array())
        .cloned()
        .unwrap_or_default())
}

#[cfg(test)]
mod tests {
    use super::queries_omit_personal_data;

    #[test]
    fn analytics_sql_has_no_personal_columns() {
        assert!(queries_omit_personal_data(false));
        assert!(queries_omit_personal_data(true));
    }
}
