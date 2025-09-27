use axum::{
    routing::{delete, get, post, put},
    Router,
};
use std::sync::Arc;
use tower::ServiceBuilder;
use tower_http::{cors::CorsLayer, trace::TraceLayer};

use crate::{handlers, state::AppState};

type MiddlewareReturnType = ServiceBuilder<
    tower::layer::util::Stack<
        CorsLayer,
        TraceLayer<
            tower_http::classify::SharedClassifier<tower_http::classify::StatusInRangeAsFailures>,
        >,
    >,
>;

pub fn create_task(state: Arc<AppState>) -> Router {
    let api_routes = Router::new()
        .route(
            "/task",
            get(handlers::get_all_task).post(handlers::create_task),
        )
        .route(
            "/task/:id",
            get(handlers::get_by_id)
                .put(handlers::update_task)
                .delete(handlers::delete_task),
        );

    Router::new()
        .route("/health", get(handlers::health_check))
        .route(
            "/info",
            get(/* your info handler here, or remove if not needed */),
        )
        .nest("/api", api_routes)
        .with_state(state)
        .layer(create_middleware_stack())
}

fn create_middleware_stack() -> MiddlewareReturnType {
    ServiceBuilder::new()
        .layer(TraceLayer::new_for_http())
        .layer(CorsLayer::permissive())
}
