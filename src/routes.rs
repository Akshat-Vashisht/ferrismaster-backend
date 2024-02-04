use crate::apis::compensation::compensation_routes;
use crate::apis::goals::goals_routes;
use crate::apis::organizations::organization_routes;
use crate::apis::projects::projects_routes;
use crate::apis::reviews::reviews_routes;
use crate::apis::scoring::scoring_routes;
use crate::apis::user::user_routes;
use crate::AppState;
use axum::Router;

pub fn configure(state: AppState) -> Router {
    Router::new()
        .nest(
            "/apis/compensation",
            compensation_routes::compensation_routes(&state),
        )
        .nest(
            "/apis/goals",
            goals_routes::organization_goal_routes(&state),
        )
        .nest(
            "/apis/organizations",
            organization_routes::organization_routes(&state),
        )
        .nest("/apis/reviews", reviews_routes::reviews_routes(&state))
        .nest("/apis/scoring", scoring_routes::scoring_routes(&state))
        .nest("/apis/user", user_routes::user_routes(&state))
        .nest("/apis/projects", projects_routes::projects_routes(&state))
}
