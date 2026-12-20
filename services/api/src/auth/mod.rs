use std::sync::Arc;

use axum::{extract::FromRequestParts, http::request::Parts};
use jsonwebtoken::{decode, decode_header, jwk::JwkSet, Algorithm, DecodingKey, Validation};
use serde::{Deserialize, Serialize};
use tokio::sync::RwLock;
use uuid::Uuid;

use crate::{error::AppError, AppState};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AuthUser {
    pub user_id: Uuid,
    pub email: Option<String>,
    pub role: Option<String>,
}

#[derive(Debug, Deserialize)]
struct SupabaseClaims {
    sub: String,
    email: Option<String>,
    role: Option<String>,
    #[allow(dead_code)]
    exp: usize,
}

#[derive(Clone)]
pub struct JwksVerifier {
    jwks_url: String,
    expected_issuer: Option<String>,
    client: reqwest::Client,
    cached_keys: Arc<RwLock<Option<JwkSet>>>,
}

impl JwksVerifier {
    pub fn new(jwks_url: String, supabase_url: &str) -> Self {
        let expected_issuer = if supabase_url.is_empty() {
            None
        } else {
            Some(format!("{}/auth/v1", supabase_url.trim_end_matches('/')))
        };

        Self {
            jwks_url,
            expected_issuer,
            client: reqwest::Client::new(),
            cached_keys: Arc::new(RwLock::new(None)),
        }
    }

    /// Creates a verifier pre-loaded with a static JwkSet (for deterministic unit/integration tests).
    pub fn with_static_jwks(jwks: JwkSet, expected_issuer: Option<String>) -> Self {
        Self {
            jwks_url: String::new(),
            expected_issuer,
            client: reqwest::Client::new(),
            cached_keys: Arc::new(RwLock::new(Some(jwks))),
        }
    }

    async fn get_jwks(&self, force_refresh: bool) -> Result<JwkSet, AppError> {
        if !force_refresh {
            if let Some(ref cached) = *self.cached_keys.read().await {
                return Ok(cached.clone());
            }
        }

        if self.jwks_url.is_empty() {
            return Err(AppError::Unauthorized("JWKS URL is not configured".into()));
        }

        let jwks = self
            .client
            .get(&self.jwks_url)
            .send()
            .await
            .map_err(|e| AppError::Internal(format!("failed to fetch JWKS: {e}")))?
            .error_for_status()
            .map_err(|e| AppError::Internal(format!("JWKS endpoint error: {e}")))?
            .json::<JwkSet>()
            .await
            .map_err(|e| AppError::Internal(format!("invalid JWKS payload: {e}")))?;

        *self.cached_keys.write().await = Some(jwks.clone());
        Ok(jwks)
    }

    pub async fn verify_token(&self, token: &str) -> Result<AuthUser, AppError> {
        let header = decode_header(token)
            .map_err(|_| AppError::Unauthorized("invalid token header".into()))?;
        let kid = header
            .kid
            .ok_or_else(|| AppError::Unauthorized("missing token key id".into()))?;

        let mut jwks = self.get_jwks(false).await?;
        let mut jwk = jwks.find(&kid).cloned();

        if jwk.is_none() && !self.jwks_url.is_empty() {
            jwks = self.get_jwks(true).await?;
            jwk = jwks.find(&kid).cloned();
        }

        let jwk = jwk.ok_or_else(|| AppError::Unauthorized("unknown signing key".into()))?;
        let decoding_key = DecodingKey::from_jwk(&jwk)
            .map_err(|_| AppError::Unauthorized("unsupported JWK format".into()))?;

        let alg = match header.alg {
            Algorithm::RS256 | Algorithm::ES256 => header.alg,
            _ => return Err(AppError::Unauthorized("unsupported token algorithm".into())),
        };

        let mut validation = Validation::new(alg);
        validation.set_audience(&["authenticated"]);
        if let Some(ref iss) = self.expected_issuer {
            validation.set_issuer(&[iss]);
        }

        let token_data = decode::<SupabaseClaims>(token, &decoding_key, &validation)
            .map_err(|_| AppError::Unauthorized("invalid or expired token".into()))?;

        let user_id = Uuid::parse_str(&token_data.claims.sub)
            .map_err(|_| AppError::Unauthorized("invalid subject UUID".into()))?;

        Ok(AuthUser {
            user_id,
            email: token_data.claims.email,
            role: token_data.claims.role,
        })
    }
}

impl FromRequestParts<AppState> for AuthUser {
    type Rejection = AppError;

    async fn from_request_parts(
        parts: &mut Parts,
        state: &AppState,
    ) -> Result<Self, Self::Rejection> {
        let auth_header = parts
            .headers
            .get(axum::http::header::AUTHORIZATION)
            .and_then(|v| v.to_str().ok())
            .ok_or_else(|| AppError::Unauthorized("missing Authorization header".into()))?;

        let token = auth_header
            .strip_prefix("Bearer ")
            .ok_or_else(|| AppError::Unauthorized("expected Bearer token".into()))?;

        state.verifier.verify_token(token).await
    }
}
