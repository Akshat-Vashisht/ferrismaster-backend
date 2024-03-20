use crate::{apis::goals::goals_handler, jwt_auth::auth, AppState};
use axum::{middleware, routing::get, Router};

pub fn organization_goal_routes(state: &AppState) -> Router {
    Router::new()
        .route(
            "/",
            get(goals_handler::get_goals).post(goals_handler::add_goal),
        )
        .route(
            "/:goal_id",
            get(goals_handler::get_goal_by_id).put(goals_handler::update_goal),
        )
        // .route("/:goal_id", get(goals_handler::get_goal_by_id))
        .route_layer(middleware::from_fn_with_state(state.clone(), auth))
        .with_state(state.clone())
}
