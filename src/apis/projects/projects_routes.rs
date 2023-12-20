// use crate::{apis::projects::projects_handler,jwt_auth::auth, AppState};
// use axum::{middleware,routing::get, Router};

// pub fn projects_routes(state: &AppState) -> Router {
//     Router::new()
//         .route(
//             "/",
//             get(projects_handler::projects_get).post(projects_handler::projects_add),
//         )
//         .route_layer(middleware::from_fn_with_state(state.clone(), auth))
//         .with_state(state.clone())
// }
