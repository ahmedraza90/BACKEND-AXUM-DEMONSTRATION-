/// -  Main module imports for the Axum web server application.
// - `State` for dependency injection and shared application state
// - `StatusCode` for HTTP response status codes (note: there's a typo in the import)
// - `Json` for JSON request/response handling
// - `get` and `post` for HTTP method routing
/// - `Router` for building the application's route structure
use axum::{
    extract::State,
    http::StatusCode,
    response::Json,
    routing::{get, post},
    Router,
};

use serde::{Deserialize, Serialize};
use std::sync::Arc;
// Async runtime and networking
use tokio::net::TcpListener;
// Middleware composition utilities
use tower::ServiceBuilder;
// HTTP middleware for CORS and request tracing
use tower_http::{cors::CorsLayer, trace::TraceLayer};
use tracing::{info, Level};
use uuid::Uuid;

#[derive(Clone)]
pub struct AppState {
    pub app_name: String,
    pub version: u32,
}

#[derive(Serialize)]
pub struct HealthResponse {
    status: String,
    timestamp: chrono::DateTime<chrono::Utc>,
    app_name: String,
    version: u32,
}

#[derive(Serialize)]
pub struct InfoResponse {
    message: String,
    request_id: Uuid,
}

async fn health_check(State(state): State<Arc<AppState>>) -> Json<HealthResponse> {
    Json(HealthResponse {
        status: ("healthy".to_string()),
        timestamp: (chrono::Utc::now()),
        app_name: (state.app_name.clone()),
        version: state.version.clone(),
    })
}

async fn get_info(State(state): State<Arc<AppState>>) -> Json<InfoResponse> {
    let request_id = Uuid::new_v4();

    info!("Processing info request with ID: {}", request_id);

    Json(InfoResponse {
        message: format!("Welcome to {}!", state.app_name),
        request_id,
    })
}

fn creates_routes(state: Arc<AppState>) -> Router {
    Router::new()
        .route("/health", get(health_check))
        .route("/info", get(get_info))
        .with_state(state)
        .layer(
            ServiceBuilder::new()
                .layer(TraceLayer::new_for_http())
                .layer(CorsLayer::permissive()),
        )
}

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    //Initialize tracing
    tracing_subscriber::fmt().with_max_level(Level::INFO).init();

    let state = Arc::new(AppState {
        app_name: "RUst Backend using Axum".to_string(),
        version: 1,
    });

    let app = creates_routes(state);

    let add = "0.0.0.0:3000";
    let listener = TcpListener::bind(add).await?;

    info!("🚀 Server starting on http://{}", add);
    info!("📊 Health check: http://{}/health", add);
    info!("ℹ️  Info endpoint: http://{}/info", add);

    axum::serve(listener, app).await?;

    Ok(())
}
