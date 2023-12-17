use crate::apis::reviews::reviews_model::{CreateReviewRequestModel, ReviewModel};
use crate::apis::user::user_model::User;
use crate::AppState;
use axum::Extension;
use axum::{extract::State, response::IntoResponse, Json};
use chrono::Utc;
use serde_json::json;
use sqlx::PgPool;
use uuid::Uuid;

pub async fn reviews_add(
    State(state): State<AppState>,
    Extension(user): Extension<User>,
    Json(body): Json<CreateReviewRequestModel>,
) -> impl IntoResponse {
    let conn = state.db_pool;
    let submitted_at = &Utc::now().naive_utc();
    let query_result = sqlx::query_as!(
        ReviewModel,
        "INSERT INTO project_reviews (id, submitted_by, status, responses , project_id, organization_id, submitted_at)VALUES ($1,$2,$3,$4,$5,$6, $7) RETURNING *",
        body.id,
        user.id,
        "SUBMITTED",
        body.responses,
        body.project_id,
        user.organization_id,
        submitted_at
    )
    .fetch_one(&conn)
    .await;
    let manager_review_request_result =
        add_manager_review_request(&conn, user, &body.id, &body.project_id).await;
    match query_result {
        Ok(review) => Json(
            json!({"Status":"Success", "User data":review , "Manager Data": manager_review_request_result}),
        ),
        Err(e) => {
            if e.to_string()
                .contains("duplicate key value violates unique constraint")
            {
                let review_id = body.id.to_string().replace("\"", "");
                return Json(json!({
                    "Status": "Failed",
                    "Description": format!("Review with id {} already exists", review_id)
                }));
            }
            Json(json!({"Status": "Failed","Description": format!("{:?}", e)}))
        }
    }
}

pub async fn add_manager_review_request(
    conn: &PgPool,
    user: User,
    original_review_id: &String,
    project_id: &String,
) -> serde_json::Value {
    let manager_id = user.manager_id;
    let organization_id = user.organization_id;
    let responses = json!({});
    let review_id = Uuid::new_v4().to_string();
    if manager_id == None {
        return json!({
            "Status": "Failed",
            "Description": "No manager found for user"
        });
    }
    let query_result = sqlx::query_as!(
        ReviewModel,
        "INSERT INTO project_reviews (id, submitted_by, status, responses , original_review_id, project_id, organization_id)VALUES ($1,$2,$3,$4,$5,$6,$7) RETURNING *",
        review_id,
        manager_id,
        "REQUESTED",
        responses,
        original_review_id,
        project_id,
        organization_id
    ).fetch_one(conn)
    .await;
    match query_result {
        Ok(review) => json!(review),
        Err(e) => json!({"Status": "Failed","Description": format!("{:?}", e)}),
    }
}
