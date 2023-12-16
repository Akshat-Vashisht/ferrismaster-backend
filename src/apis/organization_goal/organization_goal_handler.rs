use axum::{extract::State, response::IntoResponse, Json};
use serde_json::json;

use crate::apis::organization_goal::organization_goal_model::{
    CreateOrganizationGoalModel, OrganizationGoalModel,
};
use crate::AppState;

pub async fn organization_goals_get(State(state): State<AppState>) -> impl IntoResponse {
    let conn = state.db_pool;
    let query_result = sqlx::query_as!(OrganizationGoalModel, "SELECT * FROM ORGANIZATION_GOALS")
        .fetch_all(&conn)
        .await;
    if query_result.is_err() {
        return Json(json!({
            "Status": "Failed",
            "Description": "Failed to get values from the database"
        }));
    }

    let organization_goal = query_result.unwrap();
    if organization_goal.is_empty() {
        return Json(json!({
            "Status": "Failed",
            "Description": "No data found in database",
        }));
    }
    Json(json!(organization_goal))
}

pub async fn organization_goal_add(
    State(state): State<AppState>,
    Json(body): Json<CreateOrganizationGoalModel>,
) -> impl IntoResponse {
    let conn = state.db_pool;
    let query_result = sqlx::query_as!(
        OrganizationGoalModel,
        "insert into organization_goals values ($1,$2,$3,$4,$5) RETURNING *",
        body.id,
        body.name,
        body.description,
        body.status,
        body.organization_id
    )
    .fetch_one(&conn)
    .await;

    match query_result {
        Ok(organization_goal) => Json(json!({"Status":"Success","Data":organization_goal})),
        Err(e) => {
            if e.to_string()
                .contains("duplicate key value violates unique constraint")
            {
                let goal_id = body.id.to_string().replace("\"", "");
                return Json(json!({
                    "Status": "Failed",
                    "Description": format!("Goal  with goal_id {} already exists", goal_id)
                }));
            }
            Json(json!({"Status": "Failed","Description": format!("{:?}", e)}))
        }
    }
}
