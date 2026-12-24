use std::collections::HashMap;
use std::sync::{Arc, Mutex};
use std::time::Instant;

struct Bucket {
    tokens: f64,
    last_refill: Instant,
}

#[derive(Clone)]
pub struct TokenBucketLimiter {
    burst: f64,
    refill_per_sec: f64,
    max_clients: usize,
    buckets: Arc<Mutex<HashMap<String, Bucket>>>,
}

impl TokenBucketLimiter {
    pub fn new(burst: f64, refill_per_sec: f64, max_clients: usize) -> Self {
        Self {
            burst,
            refill_per_sec,
            max_clients,
            buckets: Arc::new(Mutex::new(HashMap::new())),
        }
    }

    pub fn check_and_consume(&self, client_key: &str, now: Instant) -> Result<(), u64> {
        let mut guard = self.buckets.lock().unwrap_or_else(|e| e.into_inner());

        if !guard.contains_key(client_key) && guard.len() >= self.max_clients {
            let stale_cutoff = (self.burst / self.refill_per_sec).max(1.0);
            guard.retain(|_, b| now.duration_since(b.last_refill).as_secs_f64() < stale_cutoff);
            if guard.len() >= self.max_clients {
                return Err(1);
            }
        }

        let bucket = guard
            .entry(client_key.to_string())
            .or_insert_with(|| Bucket {
                tokens: self.burst,
                last_refill: now,
            });

        let elapsed = now.duration_since(bucket.last_refill).as_secs_f64();
        bucket.tokens = (bucket.tokens + elapsed * self.refill_per_sec).min(self.burst);
        bucket.last_refill = now;

        if bucket.tokens >= 1.0 {
            bucket.tokens -= 1.0;
            Ok(())
        } else {
            let deficit = 1.0 - bucket.tokens;
            let retry_after = (deficit / self.refill_per_sec).ceil().max(1.0) as u64;
            Err(retry_after)
        }
    }
}
