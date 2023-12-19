use crate::apis::organization::organization_model::{
    CreateOrganizationDetailsModel, OrganizationDetailsModel,
};
use crate::AppState;
use axum::{extract::State, response::IntoResponse, Json};
use serde_json::json;

pub async fn organization_get(State(state): State<AppState>) -> impl IntoResponse {
    let conn = state.db_pool;
    let query_result = sqlx::query_as!(
        OrganizationDetailsModel,
        "SELECT * FROM ORGANIZATION_DETAILS"
    )
    .fetch_all(&conn)
    .await;
    if query_result.is_err() {
        return Json(json!({
            "Status": "Failed",
            "Description": "Failed to get values from the database"
        }));
    }

    let organization = query_result.unwrap();
    if organization.is_empty() {
        return Json(json!({
            "Status": "Failed",
            "Description": "No data found in database",
        }));
    }
    Json(json!(organization))
}

pub async fn organization_add(
    State(state): State<AppState>,
    Json(body): Json<CreateOrganizationDetailsModel>,
) -> impl IntoResponse {
    let conn = state.db_pool;
    let query_result = sqlx::query_as!(
        OrganizationDetailsModel,
        "INSERT INTO organization_details VALUES ($1,$2,$3,$4,$5) RETURNING *",
        body.id,
        body.name,
        body.subdomain,
        body.user_pool_id,
        body.user_pool_client_id
    )
    .fetch_one(&conn)
    .await;

    match query_result {
        Ok(organization) => Json(json!({"Status":"Success","Data":organization})),
        Err(e) => {
            if e.to_string()
                .contains("duplicate key value violates unique constraint")
            {
                let organization_id = body.id.to_string().replace("\"", "");
                return Json(json!({
                    "Status": "Failed",
                    "Description": format!("Organization ID with id {} already exists", organization_id)
                }));
            }
            Json(json!({"Status": "Failed","Description": format!("{:?}", e)}))
        }
    }
}

pub async fn get_total_organization_count(State(state): State<AppState>) -> impl IntoResponse {
    let conn = state.db_pool;
    let count_result = sqlx::query!(
        "SELECT COUNT(*) FROM ORGANIZATION_DETAILS"
    )
    .fetch_one(&conn)
    .await;

    if let Ok(result) = count_result {
        let total_count: i64 = result.count.unwrap_or_default();
        Json(json!({
            "Status": "Success",
            "TotalOrganizationCount": total_count,
        }))
    } else {
        Json(json!({
            "Status": "Failed",
            "Description": "Failed to get total organization count from the database",
        }))
    }
}