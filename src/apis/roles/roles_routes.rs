// use crate::{apis::roles::roles_handler, AppState};
// use axum::{routing::get, Router};

// pub fn roles_routes(state: &AppState) -> Router {
//     Router::new()
//         .route(
//             "/",
//             get(roles_handler::roles_get).post(roles_handler::roles_add),
//         )
//         .route(
//             "/:id",
//             get(roles_handler::roles_get_by_id)
//                 .put(roles_handler::roles_update_by_id)
//                 .delete(roles_handler::roles_delete_by_id),
//         )
//         .with_state(state.clone())
// }
