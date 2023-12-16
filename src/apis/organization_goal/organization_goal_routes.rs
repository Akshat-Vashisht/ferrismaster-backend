use crate::{apis::organization_goal::organization_goal_handler, AppState};
use axum::{routing::get,Router};

pub fn organization_goal_routes(state: &AppState) -> Router {
    Router::new()
        .route(
            "/",
            get(organization_goal_handler::organization_goals_get)
                .post(organization_goal_handler::organization_goal_add)
                .with_state(state.clone())
        )
}
