.PHONY: fmt clippy test check build run-dry run lint

fmt:
	cargo fmt --all

clippy:
	cargo clippy --workspace --all-targets -- -D warnings

test:
	cargo test --workspace

check: fmt clippy test

build:
	cargo build --release

run-dry:
	cargo run -q -p problem-miner -- run --dry-run

run:
	cargo run -q -p problem-miner -- run --cap 40

lint:
	cargo run -q -p problem-miner -- lint
