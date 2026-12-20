use axum::{
    body::Body,
    http::{Request, StatusCode},
};
use http_body_util::BodyExt;
use jsonwebtoken::jwk::JwkSet;
use tower::ServiceExt;
use tradebridge_api::{auth::JwksVerifier, build_app, config::Config, AppState};

fn test_app() -> axum::Router {
    let config = Config {
        port: 8080,
        database_url: None,
        supabase_url: String::new(),
        supabase_jwks_url: String::new(),
        cors_allowed_origins: vec!["http://localhost:3000".into()],
    };
    let state = AppState {
        db: None,
        verifier: JwksVerifier::with_static_jwks(JwkSet { keys: vec![] }, None),
    };
    build_app(state, &config)
}

#[tokio::test]
async fn health_returns_ok() {
    let app = test_app();
    let response = app
        .oneshot(
            Request::builder()
                .uri("/health")
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();

    assert_eq!(response.status(), StatusCode::OK);
    let body = response.into_body().collect().await.unwrap().to_bytes();
    let json: serde_json::Value = serde_json::from_slice(&body).unwrap();
    assert_eq!(json["status"], "ok");
    assert_eq!(json["service"], "tradebridge-api");
}

#[tokio::test]
async fn me_without_auth_returns_401() {
    let app = test_app();
    let response = app
        .oneshot(
            Request::builder()
                .uri("/api/v1/me")
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();

    assert_eq!(response.status(), StatusCode::UNAUTHORIZED);
}

#[tokio::test]
async fn me_with_invalid_bearer_returns_401() {
    let app = test_app();
    let response = app
        .oneshot(
            Request::builder()
                .uri("/api/v1/me")
                .header("Authorization", "Bearer not-a-valid-jwt")
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();

    assert_eq!(response.status(), StatusCode::UNAUTHORIZED);
}
