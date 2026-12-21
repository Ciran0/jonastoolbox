//! Deployment environments (see docs/src/hosting.md#environments).

use serde::{Deserialize, Serialize};

/// Which deployment this server is. Shown as a banner outside production.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Environment {
    /// A developer's machine.
    Local,
    /// `dev.jonastoolbox.be`: any branch, fake data.
    Dev,
    /// `staging.jonastoolbox.be`: `main`, fake data.
    Staging,
    /// `jonastoolbox.be`: real students.
    Production,
}

impl Environment {
    /// Parses `local`, `dev`, `staging` or `production`.
    pub fn parse(s: &str) -> Option<Self> {
        match s.trim().to_ascii_lowercase().as_str() {
            "local" => Some(Self::Local),
            "dev" => Some(Self::Dev),
            "staging" => Some(Self::Staging),
            "production" | "prod" => Some(Self::Production),
            _ => None,
        }
    }

    /// Lowercase name.
    pub fn name(self) -> &'static str {
        match self {
            Self::Local => "local",
            Self::Dev => "dev",
            Self::Staging => "staging",
            Self::Production => "production",
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_environment_names() {
        for env in [
            Environment::Local,
            Environment::Dev,
            Environment::Staging,
            Environment::Production,
        ] {
            assert_eq!(Environment::parse(env.name()), Some(env));
        }
        assert_eq!(Environment::parse("prod"), Some(Environment::Production));
        assert_eq!(Environment::parse("qa"), None);
    }
}
