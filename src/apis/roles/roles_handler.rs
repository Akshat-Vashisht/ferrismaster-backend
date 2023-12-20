// use axum::{
//     extract::{Path, State},
//     response::IntoResponse,
//     Json,
// };
// use chrono::Local;
// use serde_json::json;

// use crate::apis::roles::roles_model::{CreateRolesModel, RolesModel, UpdateRolesModel};
// use crate::AppState;

// pub async fn roles_get(State(state): State<AppState>) -> impl IntoResponse {
//     let conn = state.db_pool;
//     let query_result = sqlx::query_as!(RolesModel, "SELECT * FROM ROLES",)
//         .fetch_all(&conn)
//         .await;
//     if query_result.is_err() {
//         return Json(json!({
//             "Status": "Failed",
//             "Description": "Failed to get values from the database"
//         }));
//     }

//     let roles = query_result.unwrap();
//     if roles.is_empty() {
//         return Json(json!({
//             "Status": "Failed",
//             "Description": "No data found in database",
//         }));
//     }
//     Json(json!(roles))
// }

// pub async fn roles_add(
//     State(state): State<AppState>,
//     Json(body): Json<CreateRolesModel>,
// ) -> impl IntoResponse {
//     let conn = state.db_pool;
//     let query_result = sqlx::query_as!(
//         RolesModel,
//         "INSERT INTO roles VALUES ($1,$2) RETURNING *",
//         body.id,
//         body.name
//     )
//     .fetch_one(&conn)
//     .await;

//     match query_result {
//         Ok(role) => Json(json!({"Status":"Success","Data":role})),
//         Err(e) => {
//             if e.to_string()
//                 .contains("duplicate key value violates unique constraint")
//             {
//                 let role_id = body.id.to_string().replace("\"", "");
//                 return Json(json!({
//                     "Status": "Failed",
//                     "Description": format!("Role ID with id {} already exists", role_id)
//                 }));
//             }
//             Json(json!({"Status": "Failed","Description": format!("{:?}", e)}))
//         }
//     }
// }

// pub async fn roles_get_by_id(
//     Path(id): Path<String>,
//     State(state): State<AppState>,
// ) -> impl IntoResponse {
//     let conn = state.db_pool;

//     let query_result = sqlx::query_as!(RolesModel, "SELECT * FROM roles WHERE id = $1", id,)
//         .fetch_one(&conn)
//         .await;

//     match query_result {
//         Ok(role) => Json(json!(role)),
//         Err(_) => Json(json!({
//         "Status": "Failed",
//             "Description": format!("No role with id: {id}")
//         })),
//     }
// }

// pub async fn roles_update_by_id(
//     Path(id): Path<String>,
//     State(state): State<AppState>,
//     Json(body): Json<UpdateRolesModel>,
// ) -> impl IntoResponse {
//     let conn = state.db_pool;
//     let current_time = Local::now().naive_utc();

//     let query_result = sqlx::query_as!(RolesModel, "SELECT * FROM roles WHERE id = $1", id,)
//         .fetch_one(&conn)
//         .await;

//     if query_result.is_err() {
//         return Json(json!({
//             "Status": "Failed",
//             "Description": format!("No role with id: {id}")
//         }));
//     }

//     let query_result = sqlx::query_as!(
//         RolesModel,
//         "UPDATE roles SET name = $1, created_at = $2 WHERE id = $3 RETURNING *",
//         body.name,
//         current_time,
//         id,
//     )
//     .fetch_one(&conn)
//     .await;

//     match query_result {
//         Ok(role) => Json(json!({"Status":"Success",
//                             "Updated Data":role})),
//         Err(e) => Json(json!({
//             "Status": "Failed",
//             "Description": format!("Failed to update: {e}")
//         })),
//     }
// }

// pub async fn roles_delete_by_id(
//     Path(id): Path<String>,
//     State(state): State<AppState>,
// ) -> impl IntoResponse {
//     let conn = state.db_pool;

//     let query_result = sqlx::query!("DELETE FROM roles WHERE id = $1", id)
//         .execute(&conn)
//         .await
//         .unwrap()
//         .rows_affected();

//     if query_result == 0 {
//         return Json(json!({
//             "Status": "Failed",
//             "Description": format!("No role with id: {id}")
//         }));
//     }
//     Json(json!({
//         "Status": "Success",
//         "Description": format!("Successfully deleted role with id: {id}")
//     }))
// }
