mod models;
mod state;

use axum::{Json, Router, extract::State, http::StatusCode, routing::get};
use models::{CreateServiceRequest, Service};
use serde_json::json;
use state::AppState;
use tokio::net::TcpListener;

async fn list_services(State(state): State<AppState>) -> Json<Vec<models::Service>> {
    let services = state.services.lock().unwrap();
    Json(services.clone())
}

async fn health_check() -> Json<serde_json::Value> {
    Json(json!({
        "status": "healthy",
        "service": "service-registry"
    }))
}

#[tokio::main]
async fn main() {
    let state = AppState::new();

    let app = Router::new()
        .route("/health", get(health_check))
        .route("/api/v1/services", get(list_services).post(create_service))
        .with_state(state);
    let listener = TcpListener::bind("127.0.0.1:3000")
        .await
        .expect("Failed to bind to address");

    println!("Listening on 127.0.0.1:3000");

    axum::serve(listener, app).await.expect("Serve failed!");
}

async fn create_service(
    State(state): State<AppState>,
    Json(payload): Json<CreateServiceRequest>,
) -> Result<(StatusCode, Json<Service>), (StatusCode, Json<serde_json::Value>)> {
    if payload.name.trim().is_empty() {
        return Err((
            StatusCode::BAD_REQUEST,
            Json(json!({
                "error":"Service name cannot be empty"
            })),
        ));
    }

    if payload.description.trim().is_empty() {
        return Err((
            StatusCode::BAD_REQUEST,
            Json(json!({
                "error": "Service description cannot be empty"
            })),
        ));
    }
    let service = Service {
        id: uuid::Uuid::new_v4(),
        name: payload.name,
        description: payload.description,
        status: String::from("active"),
    };
    state.services.lock().unwrap().push(service.clone());
    Ok((StatusCode::CREATED, Json(service)))
}
