use std::env;

#[derive(Clone, Debug)]
pub struct AppConfig {
    pub port: u16,
    pub origin_verify_secret: String,
    pub rate_limit_burst: f64,
    pub rate_limit_refill_per_sec: f64,
    pub max_tracked_clients: usize,
    pub shutdown_drain_ms: u64,
}

impl AppConfig {
    pub fn from_env() -> Self {
        let port = env::var("PORT")
            .ok()
            .and_then(|v| v.parse::<u16>().ok())
            .unwrap_or(8080);

        let origin_verify_secret = env::var("ORIGIN_VERIFY_SECRET")
            .unwrap_or_default()
            .trim()
            .to_string();

        let rate_limit_burst = env::var("RATE_LIMIT_BURST")
            .ok()
            .and_then(|v| v.parse::<f64>().ok())
            .filter(|v| *v >= 1.0 && *v <= 100_000.0)
            .unwrap_or(50.0);

        let rate_limit_refill_per_sec = env::var("RATE_LIMIT_REFILL_PER_SEC")
            .ok()
            .and_then(|v| v.parse::<f64>().ok())
            .filter(|v| *v > 0.0 && *v <= 100_000.0)
            .unwrap_or(20.0);

        let max_tracked_clients = env::var("MAX_TRACKED_CLIENTS")
            .ok()
            .and_then(|v| v.parse::<usize>().ok())
            .filter(|v| *v >= 1 && *v <= 200_000)
            .unwrap_or(10_000);

        let shutdown_drain_ms = env::var("SHUTDOWN_DRAIN_MS")
            .ok()
            .and_then(|v| v.parse::<u64>().ok())
            .unwrap_or(1_500);

        Self {
            port,
            origin_verify_secret,
            rate_limit_burst,
            rate_limit_refill_per_sec,
            max_tracked_clients,
            shutdown_drain_ms,
        }
    }
}
