use crate::config::AppConfig;
use crate::metrics::AppMetrics;
use crate::rate_limit::TokenBucketLimiter;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::Instant;
use subtle::ConstantTimeEq;

#[derive(Clone)]
pub struct AppState {
    pub config: AppConfig,
    pub metrics: AppMetrics,
    pub limiter: TokenBucketLimiter,
    pub started_at: Instant,
    draining: Arc<AtomicBool>,
}

impl AppState {
    pub fn new(config: AppConfig) -> Self {
        let limiter = TokenBucketLimiter::new(
            config.rate_limit_burst,
            config.rate_limit_refill_per_sec,
            config.max_tracked_clients,
        );
        Self {
            config,
            metrics: AppMetrics::new(),
            limiter,
            started_at: Instant::now(),
            draining: Arc::new(AtomicBool::new(false)),
        }
    }

    pub fn is_draining(&self) -> bool {
        self.draining.load(Ordering::SeqCst)
    }

    pub fn start_draining(&self) {
        self.draining.store(true, Ordering::SeqCst);
        self.metrics.service_draining.set(1);
    }

    pub fn verify_origin_header(&self, provided: Option<&str>) -> bool {
        let expected = self.config.origin_verify_secret.as_bytes();
        if expected.is_empty() {
            return false;
        }
        let Some(candidate) = provided else {
            return false;
        };
        let cand_bytes = candidate.as_bytes();
        if expected.len() != cand_bytes.len() {
            return false;
        }
        bool::from(expected.ct_eq(cand_bytes))
    }
}
