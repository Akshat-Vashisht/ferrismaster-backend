use crate::{apis::goals::goals_handler, AppState};
use axum::{routing::get, Router};

pub fn organization_goal_routes(state: &AppState) -> Router {
    Router::new().route(
        "/",
        get(goals_handler::organization_goals_get)
            .post(goals_handler::organization_goal_add)
            .with_state(state.clone()),
    )
}
