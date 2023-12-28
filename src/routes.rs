use crate::apis::compensation::compensation_routes;
use crate::apis::organization::organization_routes;
use crate::apis::organization_goal::organization_goal_routes;
use crate::apis::paybands::paybands_routes;
// use crate::apis::positions::positions_routes;
// use crate::apis::projects::projects_routes;
use crate::apis::reviews::reviews_routes;
use crate::apis::scoring::scoring_routes;
// use crate::apis::roles::roles_routes;
use crate::apis::user::user_routes;
use crate::AppState;
use axum::Router;

pub fn configure(state: AppState) -> Router {
    Router::new()
        .nest(
            "/apis/organization",
            organization_routes::organization_routes(&state),
        )
        .nest("/apis/user", user_routes::user_routes(&state))
        .nest(
            "/apis/organization_goal",
            organization_goal_routes::organization_goal_routes(&state),
        )
        // .nest("/apis/roles", roles_routes::roles_routes(&state))
        // .nest(
        //     "/apis/positions",
        //     positions_routes::positions_routes(&state),
        // )
        .nest("/apis/paybands", paybands_routes::paybands_routes(&state))
        .nest("/apis/reviews", reviews_routes::reviews_routes(&state))
        .nest("/apis/scoring", scoring_routes::scoring_routes(&state))
        .nest(
            "/apis/compensation",
            compensation_routes::compensation_routes(&state),
        )
    // .nest("/apis/projects", projects_routes::projects_routes(&state))
}
