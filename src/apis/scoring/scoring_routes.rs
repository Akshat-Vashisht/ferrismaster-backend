use crate::{apis::scoring::scoring_handler, jwt_auth::auth, AppState};
use axum::{middleware, routing::get, routing::post, Router};

pub fn scoring_routes(state: &AppState) -> Router {
    Router::new()
        .route("/testgetunscored", get(scoring_handler::get_unscored))
        .route(
            "/reviews",
            post(scoring_handler::add_score_for_completed_reviews),
        )
        .route("/employee", post(scoring_handler::update_employee_scores))
        .route("/summary", get(scoring_handler::get_performance_summary))
        .route(
            "/summary/reports",
            get(scoring_handler::get_direct_report_summary),
        )
        .route_layer(middleware::from_fn_with_state(state.clone(), auth))
        .with_state(state.clone())
}
