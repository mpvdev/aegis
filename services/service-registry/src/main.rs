use axum::{Json, Router, routing::get};
use serde_json::json;
use tokio::net::TcpListener;

async fn health_check() -> Json<serde_json::Value> {
    Json(json!({
        "status": "healthy",
        "service": "service-registry"
    }))
}

#[tokio::main]
async fn main(){
    let app = Router::new().route("/health", get(health_check));
    let listener = TcpListener::bind("127.0.0.1:3000")
        .await
        .expect("Failed to bind to address");

    println!("Listening on 127.0.0.1:3000");

    axum::serve(listener, app)
        .await
        .expect("Serve failed!");
}