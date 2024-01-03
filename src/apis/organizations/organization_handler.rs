use crate::apis::organizations::organization_model::{InsertOrganization, OrganizationDetails};
use crate::AppState;
use axum::http::StatusCode;
use axum::{extract::State, response::IntoResponse, Json};
use serde_json::json;
use sqlx::PgPool;
use uuid::Uuid;

use super::organization_model::CreateOrganizationRequest;

pub async fn organization_get(
    State(state): State<AppState>,
) -> Result<impl IntoResponse, (StatusCode, Json<serde_json::Value>)> {
    let conn = state.db_pool;
    let result = fetch_organizations(&conn).await;

    match result {
        Ok(organizations) => {
            if organizations.is_empty() {
                return Err((
                    StatusCode::NOT_FOUND,
                    Json(json!({"Description": "No data found in database",
                    })),
                ));
            }
            Ok(Json(json!({"Data":organizations})))
        }
        Err(e) => Err((
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(json!({"Description":e.to_string()})),
        )),
    }
}

pub async fn organization_add(
    State(state): State<AppState>,
    Json(body): Json<CreateOrganizationRequest>,
) -> Result<impl IntoResponse, (StatusCode, Json<serde_json::Value>)> {
    let conn = state.db_pool;
    let organization_id = &Uuid::new_v4().to_string();
    let insert_organization_request = InsertOrganization {
        id: organization_id,
        name: &body.name,
        subdomain: &body.subdomain,
        user_pool_id: &body.user_pool_id,
        user_pool_client_id: &body.user_pool_client_id,
    };

    let result = insert_organization(&conn, insert_organization_request).await;

    match result {
        Ok(organization) => Ok(Json(json!({"Data":organization}))),
        Err(e) => Err((
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(json!({"Description":e.to_string()})),
        )),
    }
}

// pub async fn get_total_organization_count(State(state): State<AppState>) -> impl IntoResponse {
//     let conn = state.db_pool;
//     let count_result = sqlx::query!("SELECT COUNT(*) FROM ORGANIZATION_DETAILS")
//         .fetch_one(&conn)
//         .await;

//     if let Ok(result) = count_result {
//         let total_count: i64 = result.count.unwrap_or_default();
//         Json(json!({
//             "Status": "Success",
//             "TotalOrganizationCount": total_count,
//         }))
//     } else {
//         Json(json!({
//             "Status": "Failed",
//             "Description": "Failed to get total organization count from the database",
//         }))
//     }
// }

async fn fetch_organizations(conn: &PgPool) -> Result<Vec<OrganizationDetails>, sqlx::Error> {
    sqlx::query_as!(OrganizationDetails, "SELECT * FROM organization_details")
        .fetch_all(conn)
        .await
}

async fn insert_organization(
    conn: &PgPool,
    item: InsertOrganization<'_>,
) -> Result<OrganizationDetails, sqlx::Error> {
    sqlx::query_as!(
        OrganizationDetails,
        "INSERT INTO organization_details VALUES ($1,$2,$3,$4,$5) RETURNING *",
        item.id,
        item.name,
        item.subdomain,
        item.user_pool_id,
        item.user_pool_client_id
    )
    .fetch_one(conn)
    .await
}
