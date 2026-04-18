mod models;
mod db;
mod handlers;
mod error;
mod validation;
mod auth;
mod audit;
mod headers;

use axum::{
    routing::{get, post},
    Router,
    middleware,
};
use std::sync::Arc;
use tower_http::cors::{CorsLayer, Any};
use tracing_subscriber;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    // Setup logging
    tracing_subscriber::fmt()
        .with_target(false)
        .with_thread_ids(false)
        .with_file(false)
        .with_line_number(false)
        .init();

    // Initialize JWT secret - REQUIRED
    let jwt_secret = std::env::var("JWT_SECRET")
        .expect("JWT_SECRET environment variable must be set");
    auth::init_jwt_secret(jwt_secret);

    // Initialize database
    let db = Arc::new(db::Database::new("produtos.db")?);

    // Create protected routes
    let protected_routes = Router::new()
        .route("/api/produtos", post(handlers::criar_produto).get(handlers::listar_produtos))
        .route("/api/produtos/:id", get(handlers::obter_produto).put(handlers::atualizar_produto).delete(handlers::deletar_produto))
        .layer(middleware::from_fn(auth::auth_middleware))
        .with_state(db.clone());

    // Create public routes
    let public_routes = Router::new()
        .route("/health", get(handlers::health_check))
        .with_state(db);

    // Merge routers with security layers
    let app = Router::new()
        .merge(public_routes)
        .merge(protected_routes)
        .layer(
            CorsLayer::new()
                .allow_origin(Any) // Configure for production
                .allow_methods(Any)
                .allow_headers(Any)
        )
        .layer(middleware::from_fn(headers::security_headers_middleware));

    // Start server
    let listener = tokio::net::TcpListener::bind("127.0.0.1:3000").await?;
    tracing::info!("Server running on http://127.0.0.1:3000");

    axum::serve(listener, app).await?;

    Ok(())
}
