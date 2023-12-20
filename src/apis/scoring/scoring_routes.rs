use crate::{apis::scoring::scoring_handler, jwt_auth::auth, AppState};
use axum::{middleware, routing::get, Router};

pub fn scoring_routes(state: &AppState) -> Router {
    Router::new()
        .route("/", get(scoring_handler::get_unscored))
        // .route_layer(middleware::from_fn_with_state(state.clone(), auth))
        .with_state(state.clone())
}
