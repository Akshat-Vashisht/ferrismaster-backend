// use crate::{apis::positions::positions_handler, AppState};
// use axum::{routing::get, Router};

// pub fn positions_routes(state: &AppState) -> Router {
//     Router::new()
//         .route(
//             "/",
//             get(positions_handler::positions_get).post(positions_handler::positions_add),
//         )
//         .route(
//             "/:id",
//             get(positions_handler::positions_get_by_id)
//                 .put(positions_handler::positions_update_by_id)
//                 .delete(positions_handler::positions_delete_by_id),
//         )
//         .with_state(state.clone())
// }
