use crate::{apis::organizations::organization_handler, AppState};
use axum::routing::{get, Router};

pub fn organization_routes(state: &AppState) -> Router {
    Router::new()
        .route(
            "/",
            get(organization_handler::organization_get)
                .post(organization_handler::organization_add),
        )
        // .route(
        //     "/count",
        //     get(organization_handler::get_total_organization_count),
        // )
        .with_state(state.clone())
}
