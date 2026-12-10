# Justfile for orca-rust
# Run `just` to see available recipes

default: help

# Build recipes
build:
	cargo build --workspace --release

build-debug:
	cargo build --workspace

# Check recipes
check:
	cargo check --workspace --all-targets

check-release:
	cargo check --workspace --release --all-targets

# Test recipes
test:
	cargo test --workspace

test-release:
	cargo test --workspace --release

test-unit:
	cargo test --workspace --lib

test-integration:
	cargo test --workspace --test integration

# Lint recipes
clippy:
	cargo clippy --workspace --all-targets -- -D warnings

clippy-fix:
	cargo clippy --workspace --all-targets --fix --allow-dirty --allow-staged

# Format recipes
fmt:
	cargo fmt --all

fmt-check:
	cargo fmt --all -- --check

# Security audit
audit:
	cargo audit

# Documentation
doc:
	cargo doc --workspace --no-deps

doc-open:
	cargo doc --workspace --no-deps --open

# Clean
clean:
	cargo clean

# Generate lockfile
generate-lock:
	cargo generate-lockfile

# Update dependencies
update:
	cargo update --workspace

# Run CLI
run:
	cargo run --bin orca -- --help

run-serve:
	cargo run --bin orca -- serve

# Run UI
run-ui:
	cargo run --bin orca-ui

# Install tools
install-tools:
	cargo install cargo-audit cargo-outdated cargo-tree cargo-deny lefthook

# CI simulation
ci: fmt-check clippy test audit

# Help
help:
	@echo "Available recipes:"
	@echo "  build         - Build workspace in release mode"
	@echo "  build-debug   - Build workspace in debug mode"
	@echo "  check         - Check workspace (debug)"
	@echo "  check-release - Check workspace (release)"
	@echo "  test          - Run all tests"
	@echo "  test-release  - Run all tests (release)"
	@echo "  test-unit     - Run unit tests only"
	@echo "  test-integration - Run integration tests only"
	@echo "  clippy        - Run clippy with -D warnings"
	@echo "  clippy-fix    - Auto-fix clippy issues"
	@echo "  fmt           - Format code"
	@echo "  fmt-check     - Check formatting"
	@echo "  audit         - Run cargo audit"
	@echo "  doc           - Generate documentation"
	@echo "  doc-open      - Generate and open documentation"
	@echo "  clean         - Clean build artifacts"
	@echo "  generate-lock - Generate Cargo.lock"
	@echo "  update        - Update dependencies"
	@echo "  run           - Run CLI with --help"
	@echo "  run-serve     - Run daemon"
	@echo "  run-ui        - Run UI"
	@echo "  install-tools - Install development tools"
	@echo "  ci            - Run full CI pipeline locally"