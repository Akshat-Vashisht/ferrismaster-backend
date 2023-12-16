use crate::apis::reviews::reviews_model::{CreateReviewRequestModel, ReviewModel};
use crate::apis::user::user_model::User;
use crate::AppState;
use axum::Extension;
use axum::{extract::State, response::IntoResponse, Json};
use serde_json::json;

pub async fn reviews_add(
    State(state): State<AppState>,
    Extension(user): Extension<User>,
    Json(body): Json<CreateReviewRequestModel>,
) -> impl IntoResponse {
    let conn = state.db_pool;
    let query_result = sqlx::query_as!(
        ReviewModel,
        "INSERT INTO project_reviews (id, submitted_by, status, responses , project_id, organization_id)VALUES ($1,$2,$3,$4,$5,$6) RETURNING *",
        body.id,
        user.id,
        "SUBMITTED",
        body.responses,
        body.project_id,
        body.organization_id
    )
    .fetch_one(&conn)
    .await;
    // add_mamager_review_req() {
    // manager_id = SELECt manag from where id = a01
    // }
    match query_result {
        Ok(review) => Json(json!({"Status":"Success","Data":review})),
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
