use crate::apis::reviews::reviews_model::{
    CreateReviewRequestModel, GetReviewsResponse, ManagerResponseModel, ReviewModel,
};
use crate::apis::user::user_model::User;
use crate::AppState;
use axum::{
    extract::{Path, State},
    response::IntoResponse,
    Extension, Json,
};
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
        "INSERT INTO project_reviews (id, submitted_by, status, responses , project_id, organization_id, submitted_at) VALUES ($1,$2,$3,$4,$5,$6, $7) RETURNING *",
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
        "INSERT INTO project_reviews (id, submitted_by, status, responses , original_review_id, project_id, organization_id) VALUES ($1,$2,$3,$4,$5,$6,$7) RETURNING *",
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

pub async fn reviews_get(
    State(state): State<AppState>,
    Extension(user): Extension<User>,
) -> impl IntoResponse {
    let conn = state.db_pool;
    let user_id = user.id;
    let query_result = sqlx::query_as!(
        ReviewModel,
        "SELECT * FROM project_reviews WHERE submitted_by = $1",
        user_id
    )
    .fetch_all(&conn)
    .await;
    if query_result.is_err() {
        return Json(json!({
            "Status": "Failed",
            "Description": "Failed to get values from the database"
        }));
    }
    let reviews = query_result.unwrap();
    if reviews.is_empty() {
        return Json(json!({
            "Status": "Failed",
            "Description": "No reviews for that user",
        }));
    }

    let mut requested_reviews: Vec<ReviewModel> = vec![];
    let mut completed_reviews: Vec<ReviewModel> = vec![];
    for review in reviews.iter() {
        match review.status.as_str() {
            "SUBMITTED" => completed_reviews.push(review.clone()),
            "REQUESTED" => requested_reviews.push(review.clone()),
            _ => continue,
        }
    }
    let reviews = GetReviewsResponse {
        completed_reviews,
        requested_reviews,
    };
    Json(json!(reviews))
}

pub async fn reviews_get_by_id(
    Path(id): Path<String>,
    State(state): State<AppState>,
    Extension(user): Extension<User>,
) -> impl IntoResponse {
    let conn = state.db_pool;
    let query_result = sqlx::query_as!(
        ReviewModel,
        "SELECT * FROM project_reviews WHERE id = $1",
        id
    )
    .fetch_all(&conn)
    .await;

    let review = query_result.unwrap();
    if review.is_empty() {
        Json(json!({"Status":"Failed","Description":"No review for that id"}))
    } else if review[0].submitted_by != user.id {
        Json(json!({"Status":"Failed", "Description":"Only user that submitted review can view"}))
    } else {
        Json(json!({"Status":"Success","Data":review}))
    }
}

pub async fn reviews_add_manager_response(
    Path(id): Path<String>,
    State(state): State<AppState>,
    Extension(user): Extension<User>,
    Json(body): Json<ManagerResponseModel>,
) -> impl IntoResponse {
    let conn = state.db_pool;

    let query_result = sqlx::query_as!(
        ReviewModel,
        "SELECT * FROM project_reviews WHERE original_review_id = $1 and submitted_by = $2",
        id,
        user.id
    )
    .fetch_one(&conn)
    .await;

    if query_result.is_err() {
        return Json(json!({
            "Status": "Failed",
            "Description": format!("No original review with id: {} for user {}", id, user.id)
        }));
    }

    let current_time = Utc::now().naive_utc();
    let query_result = sqlx::query_as!(
        ReviewModel,
        "UPDATE project_reviews SET status = $1, responses = $2, submitted_at = $3 WHERE original_review_id = $4 RETURNING *",
        "SUBMITTED",
        body.responses,
        current_time,
        id
    )
    .fetch_one(&conn)
    .await;

    match query_result {
        Ok(review) => Json(json!({"Status":"Success",
                            "Updated Data":review})),
        Err(e) => Json(json!({
            "Status": "Failed",
            "Description": format!("Failed to update: {e}")
        })),
    }
}
