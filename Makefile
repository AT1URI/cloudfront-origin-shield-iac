.PHONY: fmt lint test build run load-test

fmt:
	cd apps/origin-guard && cargo fmt --check

lint:
	cd apps/origin-guard && cargo clippy --all-targets --locked -- -D warnings

test:
	cd apps/origin-guard && cargo test --locked

build:
	cd apps/origin-guard && cargo build --release --locked

run:
	cd apps/origin-guard && ORIGIN_VERIFY_SECRET=dev-local-secret cargo run

load-test:
	k6 run benchmarks/k6-origin-guard.js
