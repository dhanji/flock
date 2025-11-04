.PHONY: build test clean demo install help

# Default target
all: build

# Build the project
build:
	@echo "Building flock..."
	cargo build --release
	@echo "✅ Build complete. Binary available at target/release/flock"

# Run tests
test:
	@echo "Running tests..."
	cargo test
	@echo "✅ Tests complete"

# Clean build artifacts
clean:
	@echo "Cleaning build artifacts..."
	cargo clean
	@echo "✅ Clean complete"

# Run the demo
demo: build
	@echo "Running flock demo..."
	./demo.sh

# Install flock to ~/.cargo/bin
install: build
	@echo "Installing flock..."
	cargo install --path .
	@echo "✅ Flock installed to ~/.cargo/bin/flock"

# Run simple test
simple-test: build
	@echo "Running simple test..."
	./simple_test.sh

# Check code quality
check:
	@echo "Running cargo check..."
	cargo check
	@echo "Running clippy..."
	cargo clippy -- -D warnings
	@echo "Checking formatting..."
	cargo fmt --check
	@echo "✅ Code quality checks complete"

# Format code
fmt:
	@echo "Formatting code..."
	cargo fmt
	@echo "✅ Code formatted"

# Show help
help:
	@echo "Available targets:"
	@echo "  build        - Build the flock binary"
	@echo "  test         - Run all tests"
	@echo "  clean        - Clean build artifacts"
	@echo "  demo         - Run the interactive demo"
	@echo "  install      - Install flock to ~/.cargo/bin"
	@echo "  simple-test  - Run simple functionality test"
	@echo "  check        - Run code quality checks"
	@echo "  fmt          - Format code"
	@echo "  help         - Show this help message"