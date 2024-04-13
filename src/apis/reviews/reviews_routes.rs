use crate::{apis::reviews::reviews_handler, jwt_auth::auth, AppState};
use axum::{
    middleware,
    routing::{get, post},
    Router,
};

pub fn reviews_routes(state: &AppState) -> Router {
    Router::new()
        .route(
            "/",
            get(reviews_handler::reviews_get).post(reviews_handler::reviews_add),
        )
        .route("/:id", post(reviews_handler::reviews_add_manager_response))
        .route("/admin", get(reviews_handler::reviews_get_admin))
        .route(
            "/manager-count",
            get(reviews_handler::count_reviews_manager),
        )
        .route(
            "/employee-count",
            get(reviews_handler::count_reviews_employee),
        )
        .route_layer(middleware::from_fn_with_state(state.clone(), auth))
        .with_state(state.clone())
}
