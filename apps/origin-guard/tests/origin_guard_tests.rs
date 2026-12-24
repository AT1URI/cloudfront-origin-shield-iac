use axum::body::Body;
use axum::http::{Request, StatusCode};
use http_body_util::BodyExt;
use origin_guard::config::AppConfig;
use origin_guard::routes::{ORIGIN_VERIFY_HEADER, build_router};
use origin_guard::state::AppState;
use tower::ServiceExt;

fn test_config(secret: &str, burst: f64) -> AppConfig {
    AppConfig {
        port: 8080,
        origin_verify_secret: secret.to_string(),
        rate_limit_burst: burst,
        rate_limit_refill_per_sec: 1.0,
        max_tracked_clients: 100,
        shutdown_drain_ms: 0,
    }
}

#[tokio::test]
async fn direct_origin_bypass_and_bad_secret_are_blocked() {
    let secret = "edge-secret-value-0123456789abcdef";
    let app = build_router(AppState::new(test_config(secret, 10.0)));

    let missing = app
        .clone()
        .oneshot(
            Request::get("/api/v1/origin/status")
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(missing.status(), StatusCode::FORBIDDEN);

    let forged = app
        .clone()
        .oneshot(
            Request::get("/api/v1/origin/status")
                .header(ORIGIN_VERIFY_HEADER, "edge-secret-value-WRONG56789abcdef")
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(forged.status(), StatusCode::FORBIDDEN);

    let body = forged.into_body().collect().await.unwrap().to_bytes();
    assert!(!String::from_utf8(body.to_vec()).unwrap().contains(secret));

    let valid = app
        .clone()
        .oneshot(
            Request::get("/api/v1/origin/status")
                .header(ORIGIN_VERIFY_HEADER, secret)
                .header("cloudfront-viewer-country", "IN")
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(valid.status(), StatusCode::OK);
    let ok_text = String::from_utf8(
        valid
            .into_body()
            .collect()
            .await
            .unwrap()
            .to_bytes()
            .to_vec(),
    )
    .unwrap();
    assert!(ok_text.contains("\"origin_verified\":true"));
    assert!(ok_text.contains("\"viewer_country\":\"IN\""));

    let metrics = app
        .oneshot(Request::get("/metrics").body(Body::empty()).unwrap())
        .await
        .unwrap();
    assert_eq!(metrics.status(), StatusCode::OK);
    let m_text = String::from_utf8(
        metrics
            .into_body()
            .collect()
            .await
            .unwrap()
            .to_bytes()
            .to_vec(),
    )
    .unwrap();
    assert!(m_text.contains("origin_bypass_blocked_total 2"));
}

#[tokio::test]
async fn rate_limiter_blocks_burst_with_429_and_retry_after() {
    let secret = "burst-secret-0123456789abcdef";
    let app = build_router(AppState::new(test_config(secret, 2.0)));

    for _ in 0..2 {
        let resp = app
            .clone()
            .oneshot(
                Request::get("/api/v1/origin/status")
                    .header(ORIGIN_VERIFY_HEADER, secret)
                    .header("cloudfront-viewer-address", "203.0.113.10:443")
                    .body(Body::empty())
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(resp.status(), StatusCode::OK);
    }

    let throttled = app
        .clone()
        .oneshot(
            Request::get("/api/v1/origin/status")
                .header(ORIGIN_VERIFY_HEADER, secret)
                .header("cloudfront-viewer-address", "203.0.113.10:443")
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(throttled.status(), StatusCode::TOO_MANY_REQUESTS);
    assert!(throttled.headers().contains_key("retry-after"));
}

#[tokio::test]
async fn readyz_checks_secret_presence_and_drain_state() {
    let missing_secret_app = build_router(AppState::new(test_config("", 10.0)));
    let unready = missing_secret_app
        .oneshot(Request::get("/readyz").body(Body::empty()).unwrap())
        .await
        .unwrap();
    assert_eq!(unready.status(), StatusCode::SERVICE_UNAVAILABLE);

    let state = AppState::new(test_config("valid-secret-12345", 10.0));
    let app = build_router(state.clone());

    let health = app
        .clone()
        .oneshot(Request::get("/healthz").body(Body::empty()).unwrap())
        .await
        .unwrap();
    assert_eq!(health.status(), StatusCode::OK);

    let ready = app
        .clone()
        .oneshot(Request::get("/readyz").body(Body::empty()).unwrap())
        .await
        .unwrap();
    assert_eq!(ready.status(), StatusCode::OK);

    state.start_draining();
    let draining = app
        .oneshot(Request::get("/readyz").body(Body::empty()).unwrap())
        .await
        .unwrap();
    assert_eq!(draining.status(), StatusCode::SERVICE_UNAVAILABLE);
}
