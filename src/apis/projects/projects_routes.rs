use crate::{apis::projects::projects_handler, jwt_auth::auth, AppState};
use axum::{middleware, routing::get, Router};

pub fn projects_routes(state: &AppState) -> Router {
    Router::new()
        .route(
            "/",
            get(projects_handler::get_projects).post(projects_handler::add_project),
        )
        // .route("/:project_id", get(projects_handler::get_project_by_id))
        .route_layer(middleware::from_fn_with_state(state.clone(), auth))
        .with_state(state.clone())
}
