use axum::{
    body::Body,
    http::{Request, StatusCode},
};
use jsonwebtoken::jwk::JwkSet;
use tower::ServiceExt;
use tradebridge_api::{
    auth::JwksVerifier,
    build_app,
    config::Config,
    modules::{
        configuration::{
            evaluator::evaluate_formula, rules::evaluate_business_rule,
        },
        data_governance::validation::{
            is_supported_ad_valorem_duty, parse_tariff_csv, validate_classification_code,
            validate_date_range, validate_import_rows,
        },
        projects::{
            models::PoStatus,
            validation::{can_transition_po, compute_line_total},
        },
    },
    AppState,
};
use uuid::Uuid;

fn test_app() -> axum::Router {
    let config = Config {
        port: 8080,
        database_url: None,
        supabase_url: "https://example.supabase.co".to_string(),
        supabase_jwks_url: "https://example.supabase.co/auth/v1/.well-known/jwks.json".to_string(),
        cors_allowed_origins: vec!["http://localhost:3000".to_string()],
    };
    let state = AppState {
        db: None,
        verifier: JwksVerifier::with_static_jwks(
            JwkSet { keys: vec![] },
            Some("https://example.supabase.co/auth/v1".to_string()),
        ),
    };
    build_app(state, &config)
}

#[tokio::test]
async fn health_endpoint_returns_ok() {
    let app = test_app();
    let res = app
        .oneshot(
            Request::builder()
                .uri("/health")
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();

    assert_eq!(res.status(), StatusCode::OK);
}

#[tokio::test]
async fn protected_multi_tenant_routes_reject_unauthenticated_requests() {
    let org_id = Uuid::new_v4();
    let protected_paths = [
        "/api/v1/me".to_string(),
        format!("/v1/organisations/{org_id}/products"),
        format!("/v1/organisations/{org_id}/trade-projects"),
        format!("/v1/organisations/{org_id}/documents"),
        format!("/v1/organisations/{org_id}/shipments"),
        format!("/v1/organisations/{org_id}/tasks"),
        format!("/v1/organisations/{org_id}/analytics/overview"),
        "/v1/notifications".to_string(),
        "/v1/trade-data/sources".to_string(),
        "/v1/internal/data-admin/imports".to_string(),
        format!("/v1/organisations/{org_id}/feedback"),
        format!("/v1/organisations/{org_id}/formulas"),
        format!("/v1/organisations/{org_id}/business-rules"),
        format!("/v1/organisations/{org_id}/configuration-history"),
    ];

    for path in protected_paths {
        let app = test_app();
        let res = app
            .oneshot(Request::builder().uri(&path).body(Body::empty()).unwrap())
            .await
            .unwrap();
        assert_eq!(
            res.status(),
            StatusCode::UNAUTHORIZED,
            "expected 401 for unauthenticated GET {path}"
        );
    }
}

#[tokio::test]
async fn invalid_bearer_token_is_rejected_with_401() {
    let org_id = Uuid::new_v4();
    let app = test_app();
    let res = app
        .oneshot(
            Request::builder()
                .uri(format!("/v1/organisations/{org_id}/trade-projects"))
                .header("Authorization", "Bearer not.a.valid.jwt")
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();

    assert_eq!(res.status(), StatusCode::UNAUTHORIZED);
}

#[test]
fn buyer_supplier_po_lifecycle_and_decimal_precision_are_enforced() {
    // Buyer -> Supplier PO workflow
    assert!(can_transition_po(PoStatus::Draft, PoStatus::Issued));
    assert!(can_transition_po(PoStatus::Issued, PoStatus::Acknowledged));
    assert!(can_transition_po(
        PoStatus::Acknowledged,
        PoStatus::InProduction
    ));
    assert!(can_transition_po(
        PoStatus::InProduction,
        PoStatus::ReadyForDispatch
    ));
    assert!(can_transition_po(
        PoStatus::ReadyForDispatch,
        PoStatus::Dispatched
    ));
    assert!(can_transition_po(PoStatus::Dispatched, PoStatus::Completed));

    // Invalid skips / post-completion mutations must be blocked
    assert!(!can_transition_po(PoStatus::Draft, PoStatus::Acknowledged));
    assert!(!can_transition_po(PoStatus::Completed, PoStatus::Cancelled));

    // Decimal-safe minor-unit arithmetic avoids IEEE-754 drift (e.g. 0.1 + 0.2 style)
    let total = compute_line_total(3.0, 19.99).expect("valid line total");
    assert_eq!(total, 59.97);
    assert!(compute_line_total(-1.0, 10.0).is_err());
    assert!(compute_line_total(10.0, -0.01).is_err());
}

#[test]
fn phase13_classification_dates_csv_import_and_duty_type_validation() {
    assert!(validate_classification_code("HS", "610910").is_ok());
    assert!(validate_classification_code("EU_CN", "61091000").is_ok());
    assert!(validate_classification_code("ITC_HS", "61091000").is_ok());
    assert!(validate_classification_code("EU_TARIC", "6109100010").is_ok());
    assert!(validate_classification_code("EU_TARIC", "6109").is_err());

    assert!(validate_date_range("2026-12-16", None).is_ok());
    assert!(validate_date_range("2026-12-16", Some("2026-12-31")).is_ok());
    assert!(validate_date_range("2026-12-16", Some("2026-01-01")).is_err());

    assert!(is_supported_ad_valorem_duty("MFN"));
    assert!(is_supported_ad_valorem_duty("AD_VALOREM"));
    assert!(!is_supported_ad_valorem_duty("SPECIFIC"));
    assert!(!is_supported_ad_valorem_duty("COMPOUND"));

    let csv = "\
classification_system,classification_code,origin_country,destination_country,rate_type,mfn_rate_bps,effective_from,effective_to
EU_CN,61091000,IN,DE,MFN,1200,2026-12-16,
EU_CN,61091000,IN,DE,MFN,1200,2026-12-16,
EU_CN,BAD,IN,DE,MFN,1200,2026-12-16,";
    let parsed = parse_tariff_csv(csv).unwrap();
    let preview = validate_import_rows(&parsed);
    assert_eq!(preview.total_rows, 3);
    assert_eq!(preview.valid_rows.len(), 1);
    assert_eq!(preview.duplicate_rows, 1);
    assert_eq!(preview.errors.len(), 2);
}

#[tokio::test]
async fn phase14_health_liveness_readiness_request_id_and_body_limit() {
    let app = test_app();
    let live_res = app
        .oneshot(
            Request::builder()
                .uri("/health/live")
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(live_res.status(), StatusCode::OK);
    assert!(live_res.headers().contains_key("x-request-id"));

    let app2 = test_app();
    let ready_res = app2
        .oneshot(
            Request::builder()
                .uri("/health/ready")
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(ready_res.status(), StatusCode::SERVICE_UNAVAILABLE);

    // Payload > 2 MiB must be rejected with 413 Payload Too Large
    let app3 = test_app();
    let huge = vec![b'a'; 2 * 1024 * 1024 + 64];
    let limit_res = app3
        .oneshot(
            Request::builder()
                .method("POST")
                .uri("/v1/internal/data-admin/imports/preview")
                .body(Body::from(huge))
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(limit_res.status(), StatusCode::PAYLOAD_TOO_LARGE);
}

#[test]
fn configuration_formula_evaluator_and_business_rules_are_deterministic_and_safe() {
    let vars = vec![
        "product_cost".into(),
        "freight".into(),
        "insurance".into(),
        "customs_duty".into(),
        "other_costs".into(),
    ];
    let mut inputs = std::collections::HashMap::new();
    inputs.insert("product_cost".into(), 1000.0);
    inputs.insert("freight".into(), 100.0);
    inputs.insert("insurance".into(), 20.0);
    inputs.insert("customs_duty".into(), 50.0);
    inputs.insert("other_costs".into(), 30.0);

    let res = evaluate_formula(
        "product_cost + freight + insurance + customs_duty + other_costs",
        &vars,
        &inputs,
    )
    .unwrap();
    assert_eq!(res, 1200.0);

    // Reject unknown variables, unsupported functions, and division by zero
    assert!(evaluate_formula("product_cost + unknown_var", &vars, &inputs).is_err());
    assert!(evaluate_formula("eval(product_cost)", &vars, &inputs).is_err());
    inputs.insert("other_costs".into(), 0.0);
    assert!(evaluate_formula("product_cost / other_costs", &vars, &inputs).is_err());

    // Business rule threshold check
    let sample = serde_json::json!({ "quotation_total_cost": 15000.0 });
    assert!(
        evaluate_business_rule("quotation_total_cost", "GT", "10000", &sample).unwrap()
    );
    assert!(
        !evaluate_business_rule("quotation_total_cost", "LT", "10000", &sample).unwrap()
    );
}
