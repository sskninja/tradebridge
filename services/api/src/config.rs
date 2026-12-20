use std::env;

#[derive(Clone, Debug)]
pub struct Config {
    pub port: u16,
    pub database_url: Option<String>,
    pub supabase_url: String,
    pub supabase_jwks_url: String,
    pub cors_allowed_origins: Vec<String>,
}

impl Config {
    pub fn from_env() -> Self {
        let port = env::var("PORT")
            .ok()
            .and_then(|v| v.parse::<u16>().ok())
            .unwrap_or(8080);

        let database_url = env::var("DATABASE_URL").ok().filter(|s| !s.is_empty());
        let supabase_url = env::var("SUPABASE_URL").unwrap_or_default();
        let supabase_jwks_url = env::var("SUPABASE_JWKS_URL").unwrap_or_else(|_| {
            if supabase_url.is_empty() {
                String::new()
            } else {
                format!(
                    "{}/auth/v1/.well-known/jwks.json",
                    supabase_url.trim_end_matches('/')
                )
            }
        });

        let cors_allowed_origins = env::var("CORS_ALLOWED_ORIGINS")
            .unwrap_or_else(|_| "http://localhost:3000".to_string())
            .split(',')
            .map(|s| s.trim().to_string())
            .filter(|s| !s.is_empty())
            .collect();

        Self {
            port,
            database_url,
            supabase_url,
            supabase_jwks_url,
            cors_allowed_origins,
        }
    }
}
