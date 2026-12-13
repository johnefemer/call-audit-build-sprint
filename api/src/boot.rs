/// Production refuses the example JWT and the example seed passwords.
/// Any other `APP_ENV` keeps the local defaults.
pub fn production_config_error(
    app_env: &str,
    jwt_secret: &str,
    supervisor_password: &str,
    agent_password: &str,
) -> Option<&'static str> {
    if app_env != "production" {
        return None;
    }
    if jwt_secret.is_empty() || jwt_secret == "change-me-in-real-deploy" {
        return Some("JWT_SECRET is missing or still the example value");
    }
    if supervisor_password.is_empty() || supervisor_password == "supervisor" {
        return Some("SEED_SUPERVISOR_PASSWORD is missing or still the example value");
    }
    if agent_password.is_empty() || agent_password == "agent" {
        return Some("SEED_AGENT_PASSWORD is missing or still the example value");
    }
    None
}

pub fn enforce_production_config() -> anyhow::Result<()> {
    let app_env = std::env::var("APP_ENV").unwrap_or_default();
    let jwt_secret = std::env::var("JWT_SECRET").unwrap_or_default();
    let supervisor_password = std::env::var("SEED_SUPERVISOR_PASSWORD").unwrap_or_default();
    let agent_password = std::env::var("SEED_AGENT_PASSWORD").unwrap_or_default();
    if let Some(reason) =
        production_config_error(&app_env, &jwt_secret, &supervisor_password, &agent_password)
    {
        anyhow::bail!("{reason}");
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::production_config_error;

    #[test]
    fn production_rejects_example_secrets() {
        assert!(production_config_error("production", "", "s3cret-sup", "s3cret-agt").is_some());
        assert!(production_config_error(
            "production",
            "change-me-in-real-deploy",
            "s3cret-sup",
            "s3cret-agt"
        )
        .is_some());
        assert!(production_config_error(
            "production",
            "not-the-example",
            "supervisor",
            "s3cret-agt"
        )
        .is_some());
        assert!(
            production_config_error("production", "not-the-example", "s3cret-sup", "agent")
                .is_some()
        );
        assert!(
            production_config_error("production", "not-the-example", "", "s3cret-agt").is_some()
        );
    }

    #[test]
    fn development_keeps_the_example_secrets() {
        assert!(production_config_error(
            "development",
            "change-me-in-real-deploy",
            "supervisor",
            "agent"
        )
        .is_none());
        assert!(
            production_config_error("", "change-me-in-real-deploy", "supervisor", "agent")
                .is_none()
        );
    }

    #[test]
    fn production_accepts_replaced_secrets() {
        assert!(production_config_error(
            "production",
            "not-the-example",
            "s3cret-sup",
            "s3cret-agt"
        )
        .is_none());
    }
}
