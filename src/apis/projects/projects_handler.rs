// use axum::{extract::State, response::IntoResponse, Json};
// use serde_json::json;

// use crate::apis::projects::projects_model::{CreateProjectsModel, ProjectsModel};
// use crate::AppState;

// pub async fn projects_get(State(state): State<AppState>) -> impl IntoResponse {
//     let conn = state.db_pool;
//     let query_result = sqlx::query_as!(ProjectsModel, "SELECT * FROM PROJECTS",)
//         .fetch_all(&conn)
//         .await;
//     if query_result.is_err() {
//         return Json(json!({
//             "Status": "Failed",
//             "Description": "Failed to get values from the database"
//         }));
//     }

//     let projects = query_result.unwrap();
//     if projects.is_empty() {
//         return Json(json!({
//             "Status": "Failed",
//             "Description": "No data found in database",
//         }));
//     }
//     Json(json!(projects))
// }

// pub async fn projects_add(
//     State(state): State<AppState>,
//     Json(body): Json<CreateProjectsModel>,
// ) -> impl IntoResponse {
//     let conn = state.db_pool;
//     let query_result = sqlx::query_as!(
//         ProjectsModel,
//         "INSERT INTO projects VALUES ($1,$2,$3,$4) RETURNING *",
//         body.id,
//         body.name,
//         body.description,
//         body.size,
//     )
//     .fetch_one(&conn)
//     .await;
//     match query_result {
//         Ok(projects) => Json(json!({"Status":"Success","Data":projects})),
//         Err(e) => {
//             if e.to_string()
//                 .contains("duplicate key value violates unique constraint")
//             {
//                 let projects_id = body.id.to_string().replace("\"", "");
//                 return Json(json!({
//                     "Status": "Failed",
//                     "Description": format!("Project ID with id {} already exists", projects_id)
//                 }));
//             }
//             Json(json!({"Status": "Failed","Description": format!("{:?}", e)}))
//         }
//     }
// }
