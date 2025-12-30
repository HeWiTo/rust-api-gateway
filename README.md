# 🦀 Rust API Gateway

A high-performance API Gateway built in Rust using Axum framework. This project serves as a learning journey from Golang to Rust, demonstrating idiomatic Rust patterns for building production-ready web services.

## 🎯 Project Goals

This API Gateway aims to implement reverse proxy with dynamic routing configuration, JWT authentication and validation, distributed rate limiting using Redis (token bucket / sliding window), circuit breaker pattern for downstream services, request/response logging with correlation IDs, health check endpoints, and graceful shutdown handling.

## 🛠️ Tech Stack

The project uses Axum as the web framework, Tokio as the async runtime, Redis for rate limiting and caching, OpenTelemetry and tracing crate for observability, reqwest as HTTP client for proxying, and standard cargo test with mockall for testing.

## 🚀 Getting Started

### Prerequisites

You need Rust 1.75+ (we recommend using rustup) and Redis 7+ for rate limiting features (coming soon).

### Installation

Clone the repository and navigate to the project directory:

```bash
git clone https://github.com/YOUR_USERNAME/rust-api-gateway.git
cd rust-api-gateway
```

Build the project:

```bash
cargo build
```

Run the server:

```bash
cargo run
```

The server will start at `http://localhost:3000`.

### Available Endpoints

The health check endpoint at `GET /health` returns the service health status with timestamp. The info endpoint at `GET /info` returns service metadata including name, version, and Rust version. The service lookup endpoint at `GET /services/{service_id}` returns information about a registered service.

## 📁 Project Structure

```
rust-api-gateway/
├── Cargo.toml          # Dependencies and project metadata
├── Cargo.lock          # Locked dependency versions
├── src/
│   └── main.rs         # Application entry point and route definitions
└── README.md           # This file
```

As the project grows, we'll reorganize into modules for handlers, middleware, and configuration.

## 🧪 Running Tests

```bash
cargo test
```

## 🔧 Development

Run with auto-reload using cargo-watch:

```bash
cargo install cargo-watch
cargo watch -x run
```

Run with logging enabled:

```bash
RUST_LOG=debug cargo run
```

## 📊 Benchmarks

Coming soon: Performance comparison with Go implementation.

## 🗺️ Roadmap

### Week 1-4: Core Implementation
- [x] Basic Axum server setup
- [x] Health check endpoint
- [x] Service info endpoint
- [x] Path parameter extraction
- [ ] Query parameter handling
- [ ] JSON body parsing
- [ ] Basic middleware (logging)
- [ ] Error handling patterns

### Week 5-8: AWS Integration
- [ ] Lambda proxy support
- [ ] API Gateway compatibility
- [ ] DynamoDB caching

### Week 9-12: Advanced Features
- [ ] JWT authentication
- [ ] Rate limiting with Redis
- [ ] Circuit breaker
- [ ] Publish to crates.io

## 📚 Learning Resources

This project follows concepts from the Axum documentation at https://docs.rs/axum, the Tokio tutorial at https://tokio.rs/tokio/tutorial, and Rust by Example at https://doc.rust-lang.org/rust-by-example.

## 🤝 Contributing

This is a learning project, but suggestions and feedback are welcome! Feel free to open an issue or submit a PR.

## 📝 License

MIT License - feel free to use this code for your own learning journey!

---

*Built with 🦀 by Henri - transitioning from Golang to Rust*
