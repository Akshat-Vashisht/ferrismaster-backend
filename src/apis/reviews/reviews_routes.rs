use crate::{apis::reviews::reviews_handler, jwt_auth::auth, AppState};
use axum::{middleware, routing::get, Router};

pub fn reviews_routes(state: &AppState) -> Router {
    Router::new()
        .route(
            "/",
            get(reviews_handler::reviews_get).post(reviews_handler::reviews_add),
        )
        .route_layer(middleware::from_fn_with_state(state.clone(), auth))
        .with_state(state.clone())
        .route(
            "/:id",
            get(reviews_handler::reviews_get_by_id)
                .post(reviews_handler::reviews_add_manager_response),
        )
        .route_layer(middleware::from_fn_with_state(state.clone(), auth))
        .with_state(state.clone())
}
