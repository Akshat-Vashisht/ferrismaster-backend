use crate::{apis::organization::organization_handler, AppState};
use axum::routing::{get, Router};

pub fn organization_routes(state: &AppState) -> Router {
    Router::new()
        .route(
            "/",
            get(organization_handler::organization_get)
                .post(organization_handler::organization_add),
        )
        // .route_layer(middleware::from_fn_with_state(state.clone(), auth))
        .with_state(state.clone())
}
