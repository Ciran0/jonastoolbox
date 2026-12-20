//! Configuration from environment variables (see `.env.example`).
//!
//! Leptos' own settings (`LEPTOS_SITE_ADDR`, `LEPTOS_SITE_ROOT`, …) are read separately by
//! `leptos::config::get_configuration`.

use jt_core::Environment;

/// Application settings.
#[derive(Debug, Clone)]
pub struct Config {
    /// SQLite URL, e.g. `sqlite://data/dev.sqlite`.
    pub database_url: String,
    /// Which deployment this is.
    pub environment: Environment,
    /// Public base URL, e.g. `https://jonastoolbox.be`. Decides the `Secure` cookie flag.
    pub public_url: String,
    /// Session lifetime in hours.
    pub session_hours: i64,
    /// Log as JSON lines (production) instead of human-readable text.
    pub json_logs: bool,
}

/// A configuration value that could not be understood.
#[derive(Debug, thiserror::Error)]
#[error("invalid value for {name}: {value:?} ({hint})")]
pub struct ConfigError {
    name: &'static str,
    value: String,
    hint: &'static str,
}

impl Config {
    /// Reads the configuration from the process environment.
    pub fn from_env() -> Result<Self, ConfigError> {
        Self::from_lookup(|name| std::env::var(name).ok())
    }

    /// Reads the configuration through `get` (testable without touching the environment).
    pub fn from_lookup(get: impl Fn(&str) -> Option<String>) -> Result<Self, ConfigError> {
        let env_value = get("JT_ENV").unwrap_or_else(|| "local".into());
        let environment = Environment::parse(&env_value).ok_or(ConfigError {
            name: "JT_ENV",
            value: env_value,
            hint: "local, dev, staging or production",
        })?;
        let hours_value = get("JT_SESSION_HOURS").unwrap_or_else(|| "12".into());
        let session_hours = hours_value
            .parse::<i64>()
            .ok()
            .filter(|h| (1..=24 * 30).contains(h))
            .ok_or(ConfigError {
                name: "JT_SESSION_HOURS",
                value: hours_value,
                hint: "a number of hours between 1 and 720",
            })?;
        let public_url = get("JT_PUBLIC_URL").unwrap_or_else(|| "http://127.0.0.1:3000".into());
        if environment == Environment::Production && !public_url.starts_with("https://") {
            return Err(ConfigError {
                name: "JT_PUBLIC_URL",
                value: public_url,
                hint: "production must use https://",
            });
        }
        Ok(Self {
            database_url: get("DATABASE_URL").unwrap_or_else(|| "sqlite://data/dev.sqlite".into()),
            environment,
            public_url,
            session_hours,
            json_logs: get("JT_LOG_FORMAT")
                .map(|f| f == "json")
                .unwrap_or(environment != Environment::Local),
        })
    }

    /// Whether cookies must carry the `Secure` flag.
    pub fn secure_cookies(&self) -> bool {
        self.public_url.starts_with("https://")
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashMap;

    fn config(vars: &[(&str, &str)]) -> Result<Config, ConfigError> {
        let map: HashMap<String, String> = vars
            .iter()
            .map(|(k, v)| (k.to_string(), v.to_string()))
            .collect();
        Config::from_lookup(|k| map.get(k).cloned())
    }

    #[test]
    fn defaults_suit_local_development() {
        let c = config(&[]).expect("defaults");
        assert_eq!(c.environment, Environment::Local);
        assert_eq!(c.session_hours, 12);
        assert!(!c.secure_cookies() && !c.json_logs);
    }

    #[test]
    fn production_requires_https() {
        assert!(config(&[("JT_ENV", "production"), ("JT_PUBLIC_URL", "http://x")]).is_err());
        let c = config(&[
            ("JT_ENV", "production"),
            ("JT_PUBLIC_URL", "https://jonastoolbox.be"),
        ])
        .expect("valid");
        assert!(c.secure_cookies() && c.json_logs);
    }

    #[test]
    fn rejects_bad_values() {
        assert!(config(&[("JT_ENV", "qa")]).is_err());
        assert!(config(&[("JT_SESSION_HOURS", "0")]).is_err());
        assert!(config(&[("JT_SESSION_HOURS", "abc")]).is_err());
    }
}
