use axum::{
    routing::get,
    Router,
    Json,
    extract::Path,
};
use serde::Serialize;

#[tokio::main]
async fn main() {
    tracing_subscriber::fmt::init();

    let app = Router::new()
        .route("/health", get(health_check))
        .route("/info", get(info))
        .route("/services/{service_id}", get(get_service));

    let listener = tokio::net::TcpListener::bind("0.0.0.0:3000")
        .await
        .unwrap();

    tracing::info!("Server running on http://localhost:3000");

    axum::serve(listener, app)
        .await
        .unwrap();
}

#[derive(Serialize)]
struct HealthResponse {
    status: String,
    timestamp: i64,
}

async fn health_check() -> Json<HealthResponse> {
    let response = HealthResponse {
        status: String::from("healthy"),
        timestamp: chrono::Utc::now().timestamp(),
    };

    Json(response)
}

#[derive(Serialize)]
struct InfoResponse {
    name: String,
    version: String,
    rust_version: String,
}

async fn info() -> Json<InfoResponse> {
    let response = InfoResponse {
        name: String::from("rust-api-gateway"),
        version: String::from("0.1.0"),
        rust_version: String::from("1.93.0-nightly"),
    };

    Json(response)
}

#[derive(Serialize)]
struct ServiceResponse {
    service_id: String,
    status: String,
    message: String,
}

async fn get_service(Path(service_id): Path<String>) -> Json<ServiceResponse> {
    Json(ServiceResponse {
        service_id: service_id.clone(), 
        status: String::from("active"), 
        message: format!("Service {} is running", service_id),
    })
}
