use serde::Deserialize;

#[derive(Debug, Clone, Deserialize)]
pub struct Config {
    pub database_url: String,
    pub jwt_secret: String,
    pub server_address: String,
    pub redis_url: String,
    pub admin_username: Option<String>,
    pub admin_email: Option<String>,
    pub admin_password: Option<String>,
}

/// Minimum accepted JWT secret length (characters).
const MIN_JWT_SECRET_LEN: usize = 32;

/// Substrings that only ever appear in placeholder / example secrets.
/// Checked case-insensitively. Randomly generated secrets (hex / base64)
/// effectively never contain any of these, so real production keys are
/// not rejected by this check.
const JWT_PLACEHOLDER_MARKERS: &[&str] = &[
    "your-super-secret",
    "your-secret",
    "change-me",
    "changeme",
    "change-in-production",
    "change-this",
    "secret",
    "placeholder",
];

impl Config {
    pub fn from_env() -> Self {
        let jwt_secret = std::env::var("JWT_SECRET").expect("JWT_SECRET is required");
        validate_jwt_secret(&jwt_secret);

        Self {
            database_url: std::env::var("DATABASE_URL").expect("DATABASE_URL is required"),
            jwt_secret,
            server_address: std::env::var("SERVER_ADDRESS")
                .unwrap_or_else(|_| "0.0.0.0:8080".to_string()),
            redis_url: std::env::var("REDIS_URL")
                .unwrap_or_else(|_| "redis://localhost:6379".to_string()),
            admin_username: std::env::var("ADMIN_USERNAME").ok(),
            admin_email: std::env::var("ADMIN_EMAIL").ok(),
            admin_password: std::env::var("ADMIN_PASSWORD").ok(),
        }
    }
}

/// Refuse to start with a placeholder or too-short JWT secret.
///
/// Panics with an actionable message telling the operator how to generate
/// a strong secret. Called from `Config::from_env`, i.e. at startup,
/// before any listener is bound or token is minted.
fn validate_jwt_secret(secret: &str) {
    if secret.len() < MIN_JWT_SECRET_LEN {
        panic!(
            "JWT_SECRET is too short ({} chars, minimum is {}). Generate a strong secret with: openssl rand -hex 32",
            secret.len(),
            MIN_JWT_SECRET_LEN
        );
    }
    let lower = secret.to_lowercase();
    for marker in JWT_PLACEHOLDER_MARKERS {
        if lower.contains(marker) {
            panic!(
                "JWT_SECRET looks like a placeholder (contains {:?}). Generate a strong secret with: openssl rand -hex 32 and set it via the JWT_SECRET environment variable",
                marker
            );
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn accepts_strong_random_secret() {
        // 64 hex chars, as produced by `openssl rand -hex 32`.
        validate_jwt_secret(
            "9f2c4a7d1e8b0365a4f7c2d9e018b3a6c5d4e7f8091a2b3c4d5e6f708192a3b4c",
        );
    }

    #[test]
    #[should_panic(expected = "too short")]
    fn rejects_short_secret() {
        validate_jwt_secret("short-secret-value-123");
    }

    #[test]
    #[should_panic(expected = "placeholder")]
    fn rejects_old_default_secret() {
        validate_jwt_secret("your-super-secret-jwt-key-change-in-production");
    }

    #[test]
    #[should_panic(expected = "placeholder")]
    fn rejects_change_me_secret() {
        validate_jwt_secret("change-me-generate-with-openssl-rand-hex-32");
    }
}
