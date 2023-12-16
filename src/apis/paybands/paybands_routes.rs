use crate::{apis::paybands::paybands_handler, AppState};
use axum::{routing::get, Router};

pub fn paybands_routes(state: &AppState) -> Router {
    Router::new()
        .route(
            "/",
            get(paybands_handler::paybands_get).post(paybands_handler::paybands_add),
        )
        .with_state(state.clone())
}
