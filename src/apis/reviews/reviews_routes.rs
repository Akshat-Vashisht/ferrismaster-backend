use crate::{apis::reviews::reviews_handler, AppState, jwt_auth::auth};
use axum::{
    routing::{get, post},
    Router, middleware,
};

pub fn reviews_routes(state: &AppState) -> Router {
    Router::new()
        .route(
            "/",
            // get(reviews_handler::reviews_get)
            post(reviews_handler::reviews_add),
        )
        .route_layer(middleware::from_fn_with_state(state.clone(), auth))
        .with_state(state.clone())
}
