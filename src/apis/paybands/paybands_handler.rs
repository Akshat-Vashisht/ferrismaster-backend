use axum::{extract::State, response::IntoResponse, Json};
use serde_json::json;

use crate::apis::paybands::paybands_model::{
    PaybandsModel,CreatePaybandsModel,
};
use crate::AppState;

pub async fn paybands_get(State(state): State<AppState>) -> impl IntoResponse {
    let conn = state.db_pool;
    let query_result = sqlx::query_as!(
        PaybandsModel,
        "SELECT * FROM PAYBANDS",
    )
    .fetch_all(&conn)
    .await;
    if query_result.is_err() {
        return Json(json!({
            "Status": "Failed",
            "Description": "Failed to get values from the database"
        }));
    }

    let paybands = query_result.unwrap();
    if paybands.is_empty() {
        return Json(json!({
            "Status": "Failed",
            "Description": "No data found in database",
        }));
    }
    Json(json!(paybands))
}

pub async fn paybands_add(
    State(state): State<AppState>,
    Json(body): Json<CreatePaybandsModel>,
) -> impl IntoResponse {
    let conn = state.db_pool;
    let query_result = sqlx::query_as!(
        PaybandsModel,
        "insert into paybands values ($1,$2,$3,$4,$5,$6) RETURNING *",
        body.id,
        body.organization_id,
        body.high,
        body.mid,
        body.low,
        body.position_id
    )
    .fetch_one(&conn)
    .await;
    match query_result {
        Ok(paybands) => Json(json!({"Status":"Success","Data":paybands})),
        Err(e) => {
            if e.to_string()
                .contains("duplicate key value violates unique constraint")
            {
                let payband_id = body.id.to_string().replace("\"", "");
                return Json(json!({
                    "Status": "Failed",
                    "Description": format!("Organization ID with id {} already exists", payband_id)
                }));
            }
            Json(json!({"Status": "Failed","Description": format!("{:?}", e)}))
        }
    }
}