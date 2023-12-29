use crate::{apis::compensation::compensation_handler, jwt_auth::auth, AppState};
use axum::{
    middleware,
    routing::{get, Router},
};

pub fn compensation_routes(state: &AppState) -> Router {
    Router::new()
        .route("/", get(compensation_handler::get_compensation))
        .route(
            "/:user_id",
            get(compensation_handler::get_compensation_by_user_id),
        )
        .route("/paybands", get(compensation_handler::get_paybands))
        .route(
            "/paybands/:title",
            get(compensation_handler::get_paybands_by_title),
        )
        .route("/budget", get(compensation_handler::get_budget_data))
        .route_layer(middleware::from_fn_with_state(state.clone(), auth))
        .with_state(state.clone())
}
