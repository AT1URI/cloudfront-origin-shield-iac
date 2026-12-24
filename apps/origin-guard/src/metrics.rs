use prometheus_client::encoding::EncodeLabelSet;
use prometheus_client::encoding::text::encode;
use prometheus_client::metrics::counter::Counter;
use prometheus_client::metrics::family::Family;
use prometheus_client::metrics::gauge::Gauge;
use prometheus_client::metrics::histogram::{Histogram, exponential_buckets};
use prometheus_client::registry::Registry;
use std::sync::{Arc, Mutex};

#[derive(Clone, Debug, Hash, PartialEq, Eq, EncodeLabelSet)]
pub struct OutcomeLabel {
    pub outcome: String,
}

#[derive(Clone, Debug, Hash, PartialEq, Eq, EncodeLabelSet)]
pub struct HttpLatencyLabels {
    pub path: String,
}

#[derive(Clone)]
pub struct AppMetrics {
    registry: Arc<Mutex<Registry>>,
    pub origin_requests_total: Family<OutcomeLabel, Counter>,
    pub origin_bypass_blocked_total: Counter,
    pub origin_rate_limited_total: Counter,
    pub http_request_duration_seconds: Family<HttpLatencyLabels, Histogram>,
    pub service_draining: Gauge,
}

impl Default for AppMetrics {
    fn default() -> Self {
        Self::new()
    }
}

impl AppMetrics {
    pub fn new() -> Self {
        let mut registry = Registry::default();

        let origin_requests_total = Family::<OutcomeLabel, Counter>::default();
        registry.register(
            "origin_requests",
            "Total requests evaluated by origin-guard",
            origin_requests_total.clone(),
        );

        let origin_bypass_blocked_total = Counter::default();
        registry.register(
            "origin_bypass_blocked",
            "Requests rejected due to missing or invalid X-Origin-Verify header",
            origin_bypass_blocked_total.clone(),
        );

        let origin_rate_limited_total = Counter::default();
        registry.register(
            "origin_rate_limited",
            "Requests rejected by the edge token-bucket rate limiter",
            origin_rate_limited_total.clone(),
        );

        let http_request_duration_seconds =
            Family::<HttpLatencyLabels, Histogram>::new_with_constructor(|| {
                Histogram::new(exponential_buckets(0.0005, 2.0, 12))
            });
        registry.register(
            "http_request_duration_seconds",
            "Request evaluation latency in seconds",
            http_request_duration_seconds.clone(),
        );

        let service_draining = Gauge::default();
        registry.register(
            "service_draining",
            "1 while draining connections prior to shutdown, 0 otherwise",
            service_draining.clone(),
        );

        Self {
            registry: Arc::new(Mutex::new(registry)),
            origin_requests_total,
            origin_bypass_blocked_total,
            origin_rate_limited_total,
            http_request_duration_seconds,
            service_draining,
        }
    }

    pub fn render_openmetrics(&self) -> Result<String, String> {
        let mut buf = String::new();
        let guard = self
            .registry
            .lock()
            .map_err(|_| "metrics registry poisoned".to_string())?;
        encode(&mut buf, &guard).map_err(|e| e.to_string())?;
        Ok(buf)
    }
}
