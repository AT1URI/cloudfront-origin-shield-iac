use crate::metrics::{HttpLatencyLabels, OutcomeLabel};
use crate::state::AppState;
use axum::Json;
use axum::Router;
use axum::extract::{Request, State};
use axum::http::header::CONTENT_TYPE;
use axum::http::{HeaderMap, HeaderValue, StatusCode};
use axum::middleware::{self, Next};
use axum::response::{IntoResponse, Response};
use axum::routing::get;
use std::time::Instant;
use tower_http::limit::RequestBodyLimitLayer;
use tower_http::request_id::{MakeRequestUuid, PropagateRequestIdLayer, SetRequestIdLayer};
use tracing::warn;

pub const ORIGIN_VERIFY_HEADER: &str = "x-origin-verify";

pub fn build_router(state: AppState) -> Router {
    Router::new()
        .route("/healthz", get(healthz))
        .route("/readyz", get(readyz))
        .route("/metrics", get(metrics))
        .route("/api/v1/origin/status", get(origin_status))
        .layer(RequestBodyLimitLayer::new(32 * 1024))
        .layer(PropagateRequestIdLayer::x_request_id())
        .layer(SetRequestIdLayer::x_request_id(MakeRequestUuid))
        .layer(middleware::from_fn_with_state(
            state.clone(),
            security_and_latency_middleware,
        ))
        .with_state(state)
}

async fn security_and_latency_middleware(
    State(state): State<AppState>,
    req: Request,
    next: Next,
) -> Response {
    let path = req.uri().path().to_string();
    let start = Instant::now();
    let mut response = next.run(req).await;

    let headers = response.headers_mut();
    headers.insert(
        "x-content-type-options",
        HeaderValue::from_static("nosniff"),
    );
    headers.insert("x-frame-options", HeaderValue::from_static("DENY"));
    headers.insert("referrer-policy", HeaderValue::from_static("no-referrer"));

    if path != "/metrics" && path != "/healthz" {
        let elapsed = start.elapsed().as_secs_f64();
        state
            .metrics
            .http_request_duration_seconds
            .get_or_create(&HttpLatencyLabels { path })
            .observe(elapsed);
    }

    response
}

async fn healthz() -> (StatusCode, Json<serde_json::Value>) {
    (StatusCode::OK, Json(serde_json::json!({ "status": "ok" })))
}

async fn readyz(State(state): State<AppState>) -> (StatusCode, Json<serde_json::Value>) {
    if state.is_draining() {
        return (
            StatusCode::SERVICE_UNAVAILABLE,
            Json(serde_json::json!({ "status": "draining" })),
        );
    }
    if state.config.origin_verify_secret.is_empty() {
        return (
            StatusCode::SERVICE_UNAVAILABLE,
            Json(serde_json::json!({ "status": "missing_origin_secret" })),
        );
    }
    (
        StatusCode::OK,
        Json(serde_json::json!({ "status": "ready" })),
    )
}

async fn metrics(State(state): State<AppState>) -> Response {
    match state.metrics.render_openmetrics() {
        Ok(body) => {
            let mut resp = (StatusCode::OK, body).into_response();
            resp.headers_mut().insert(
                CONTENT_TYPE,
                HeaderValue::from_static(
                    "application/openmetrics-text; version=1.0.0; charset=utf-8",
                ),
            );
            resp
        }
        Err(err) => (
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(serde_json::json!({ "error": err })),
        )
            .into_response(),
    }
}

fn extract_client_key(headers: &HeaderMap) -> String {
    if let Some(viewer) = headers
        .get("cloudfront-viewer-address")
        .and_then(|v| v.to_str().ok())
    {
        return viewer
            .split(':')
            .next()
            .unwrap_or("unknown")
            .trim()
            .to_string();
    }
    if let Some(xff) = headers.get("x-forwarded-for").and_then(|v| v.to_str().ok()) {
        return xff
            .split(',')
            .next()
            .unwrap_or("unknown")
            .trim()
            .to_string();
    }
    "unknown".to_string()
}

async fn origin_status(State(state): State<AppState>, headers: HeaderMap) -> Response {
    let provided = headers
        .get(ORIGIN_VERIFY_HEADER)
        .and_then(|v| v.to_str().ok());

    if !state.verify_origin_header(provided) {
        state.metrics.origin_bypass_blocked_total.inc();
        state
            .metrics
            .origin_requests_total
            .get_or_create(&OutcomeLabel {
                outcome: "blocked_origin_bypass".to_string(),
            })
            .inc();
        warn!(
            has_header = provided.is_some(),
            "blocked request failing X-Origin-Verify validation"
        );
        return (
            StatusCode::FORBIDDEN,
            Json(serde_json::json!({
                "error": "direct origin access forbidden"
            })),
        )
            .into_response();
    }

    let client_key = extract_client_key(&headers);
    if let Err(retry_after) = state.limiter.check_and_consume(&client_key, Instant::now()) {
        state.metrics.origin_rate_limited_total.inc();
        state
            .metrics
            .origin_requests_total
            .get_or_create(&OutcomeLabel {
                outcome: "rate_limited".to_string(),
            })
            .inc();
        let mut resp = (
            StatusCode::TOO_MANY_REQUESTS,
            Json(serde_json::json!({ "error": "rate limit exceeded" })),
        )
            .into_response();
        if let Ok(val) = HeaderValue::from_str(&retry_after.to_string()) {
            resp.headers_mut().insert("retry-after", val);
        }
        return resp;
    }

    state
        .metrics
        .origin_requests_total
        .get_or_create(&OutcomeLabel {
            outcome: "allowed".to_string(),
        })
        .inc();

    let viewer_country = headers
        .get("cloudfront-viewer-country")
        .and_then(|v| v.to_str().ok())
        .unwrap_or("UN");

    let request_id = headers
        .get("x-request-id")
        .and_then(|v| v.to_str().ok())
        .unwrap_or("none");

    (
        StatusCode::OK,
        Json(serde_json::json!({
            "service": "origin-guard",
            "origin_verified": true,
            "viewer_country": viewer_country,
            "request_id": request_id,
            "uptime_seconds": state.started_at.elapsed().as_secs(),
        })),
    )
        .into_response()
}
