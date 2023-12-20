// use axum::{
//     extract::{Path, State},
//     response::IntoResponse,
//     Json,
// };
// use chrono::Local;
// use serde_json::json;

// use crate::apis::positions::positions_model::{
//     CreatePositionsModel, PositionsModel, UpdatePositionsModel,
// };
// use crate::AppState;

// pub async fn positions_get(State(state): State<AppState>) -> impl IntoResponse {
//     let conn = state.db_pool;
//     let query_result = sqlx::query_as!(PositionsModel, "SELECT * FROM POSITIONS")
//         .fetch_all(&conn)
//         .await;
//     if query_result.is_err() {
//         return Json(json!({
//             "Status": "Failed",
//             "Description": "Failed to get values from the database"
//         }));
//     }

//     let positions = query_result.unwrap();
//     if positions.is_empty() {
//         return Json(json!({
//             "Status": "Failed",
//             "Description": "No data found in database",
//         }));
//     }
//     Json(json!(positions))
// }

// pub async fn positions_add(
//     State(state): State<AppState>,
//     Json(body): Json<CreatePositionsModel>,
// ) -> impl IntoResponse {
//     let conn = state.db_pool;
//     let query_result = sqlx::query_as!(
//         PositionsModel,
//         "INSERT INTO positions VALUES ($1,$2) RETURNING *",
//         body.id,
//         body.name,
//     )
//     .fetch_one(&conn)
//     .await;

//     match query_result {
//         Ok(position) => Json(json!({"Status":"Success","Data":position})),
//         Err(e) => {
//             if e.to_string()
//                 .contains("duplicate key value violates unique constraint")
//             {
//                 let position_id = body.id.to_string().replace("\"", "");
//                 return Json(json!({
//                     "Status": "Failed",
//                     "Description": format!("Position ID with id {} already exists", position_id)
//                 }));
//             }
//             Json(json!({"Status": "Failed","Description": format!("{:?}", e)}))
//         }
//     }
// }

// pub async fn positions_get_by_id(
//     Path(id): Path<String>,
//     State(state): State<AppState>,
// ) -> impl IntoResponse {
//     let conn = state.db_pool;

//     let query_result = sqlx::query_as!(PositionsModel, "SELECT * FROM positions WHERE id = $1", id)
//         .fetch_one(&conn)
//         .await;

//     match query_result {
//         Ok(position) => Json(json!(position)),
//         Err(_) => Json(json!({
//         "Status": "Failed",
//             "Description": format!("No position with id: {id}")
//         })),
//     }
// }

// pub async fn positions_update_by_id(
//     Path(id): Path<String>,
//     State(state): State<AppState>,
//     Json(body): Json<UpdatePositionsModel>,
// ) -> impl IntoResponse {
//     let conn = state.db_pool;
//     let current_time = Local::now().naive_utc();

//     let query_result = sqlx::query_as!(PositionsModel, "SELECT * FROM positions WHERE id = $1", id)
//         .fetch_one(&conn)
//         .await;

//     if query_result.is_err() {
//         return Json(json!({
//             "Status": "Failed",
//             "Description": format!("No position with id: {id}")
//         }));
//     }

//     let query_result = sqlx::query_as!(
//         PositionsModel,
//         "UPDATE positions SET name = $1, created_at = $2 WHERE id = $3 RETURNING *",
//         body.name,
//         current_time,
//         id
//     )
//     .fetch_one(&conn)
//     .await;

//     match query_result {
//         Ok(position) => Json(json!({"Status":"Success",
//                             "Updated Data":position})),
//         Err(e) => Json(json!({
//             "Status": "Failed",
//             "Description": format!("Failed to update: {e}")
//         })),
//     }
// }

// pub async fn positions_delete_by_id(
//     Path(id): Path<String>,
//     State(state): State<AppState>,
// ) -> impl IntoResponse {
//     let conn = state.db_pool;

//     let query_result = sqlx::query!("DELETE FROM positions WHERE id = $1", id)
//         .execute(&conn)
//         .await
//         .unwrap()
//         .rows_affected();

//     if query_result == 0 {
//         return Json(json!({
//             "Status": "Failed",
//             "Description": format!("No position with id: {id}")
//         }));
//     }
//     Json(json!({
//         "Status": "Success",
//         "Description": format!("Successfully deleted position with id: {id}")
//     }))
// }
