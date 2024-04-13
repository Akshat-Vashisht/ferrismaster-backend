use crate::apis::reviews::reviews_model::{
    CountReviews, CreateReviewRequest, GetReviewsResponse, ManagerResponseModel, ProjectReview,
};
use crate::apis::user::user_model::{User, UserRole};
use crate::AppState;
use axum::http::StatusCode;
use axum::{
    extract::{Path, State},
    response::IntoResponse,
    Extension, Json,
};
use chrono::Utc;
use serde_json::json;
use sqlx::{PgPool, Pool, Postgres};
use uuid::Uuid;

use super::reviews_model::{ProjectReviewWithProjectName, ProjectReviewWithProjectNameForAdmin};

pub async fn reviews_add(
    State(state): State<AppState>,
    Extension(user): Extension<User>,
    Json(body): Json<CreateReviewRequest>,
) -> impl IntoResponse {
    let user_role: UserRole = user.role.clone().into();
    if user_role != UserRole::Employee {
        return Err((
            StatusCode::UNAUTHORIZED,
            Json(json!({"Description":"Only employee can access"})),
        ));
    }
    let conn: Pool<Postgres> = state.db_pool;
    let submitted_at = &Utc::now().naive_utc();
    let review_id = &Uuid::new_v4().to_string();
    let employee_name = user.first_name.to_string() + " " + &user.last_name;

    let query_result = sqlx::query_as!(
        ProjectReview,
        "INSERT INTO project_reviews (id, organization_id, submitted_by, employee_name, project_id, status, schema_id, responses, submitted_at) VALUES ($1,$2,$3,$4,$5,$6, $7, $8, $9) RETURNING *",
        review_id,
        user.organization_id,
        user.id,
        employee_name,
        body.project_id,
        "SUBMITTED",
        body.schema_id,
        body.responses,
        submitted_at
    )
    .fetch_one(&conn)
    .await;
    let manager_schema_id = get_manager_schema_id(&body.schema_id);
    let manager_review_request_result =
        add_manager_review_request(&conn, user, &body, &manager_schema_id, review_id).await;
    match query_result {
        Ok(review) => Ok(Json(
            json!({"User Data":review , "Manager Data": manager_review_request_result}),
        )),
        Err(e) => Err((
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(json!({"Description": e.to_string()})),
        )),
    }
}

pub async fn add_manager_review_request(
    conn: &PgPool,
    user: User,
    body: &CreateReviewRequest,
    schema_id: &str,
    orignal_review_id: &String,
) -> serde_json::Value {
    if user.manager_id.is_none() {
        return json!({
            "Description": "No manager found for user"
        });
    }
    let review_id = Uuid::new_v4().to_string();
    let responses = json!({});
    let employee_name = user.first_name.to_string() + " " + &user.last_name;
    let query_result = sqlx::query_as!(
        ProjectReview,
        "INSERT INTO project_reviews (id, organization_id, submitted_by, employee_name, project_id, status, schema_id, responses , original_review_id ) VALUES ($1,$2,$3,$4,$5,$6,$7,$8,$9) RETURNING *",
        review_id,
        user.organization_id,
        user.manager_id,
        employee_name,
        body.project_id,
        "REQUESTED",
        schema_id,
        responses,
        orignal_review_id,
    ).fetch_one(conn)
    .await;
    match query_result {
        Ok(review) => json!(review),
        Err(e) => json!({"Description": e.to_string()}),
    }
}

pub async fn reviews_get(
    State(state): State<AppState>,
    Extension(user): Extension<User>,
) -> impl IntoResponse {
    let user_role: UserRole = user.role.into();
    if user_role != UserRole::Employee && user_role != UserRole::Manager {
        return Err((
            StatusCode::UNAUTHORIZED,
            Json(json!({"Description":"Only employee or manager can access"})),
        ));
    }
    let conn = state.db_pool;
    let user_id = user.id;
    let query_result = sqlx::query_as!(
        ProjectReviewWithProjectName,
        "SELECT pr.id, pr.organization_id, pr.submitted_by, pr.employee_name, pr.project_id, pr.status, pr.schema_id,
        pr.responses, pr.original_review_id, pr.created_at, pr.submitted_at, projects.name as project_name, projects.size as project_size, projects.description as project_description
        FROM project_reviews as pr LEFT JOIN projects on pr.project_id = projects.id WHERE 
        pr.submitted_by = $1",
        user_id
    )
    .fetch_all(&conn)
    .await;
    if query_result.is_err() {
        return Err((
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(json!({"Description": "Failed to get values from the database"})),
        ));
    }
    let reviews = query_result.unwrap();
    if reviews.is_empty() {
        return Err((
            StatusCode::NOT_FOUND,
            Json(json!({"Description": "No reviews for that user"})),
        ));
    }

    let mut requested_reviews: Vec<ProjectReviewWithProjectName> = vec![];
    let mut completed_reviews: Vec<ProjectReviewWithProjectName> = vec![];
    for review in reviews.iter() {
        match review.status.to_owned().unwrap_or_default().as_str() {
            "SUBMITTED" => completed_reviews.push(review.clone()),
            "REQUESTED" => requested_reviews.push(review.clone()),
            _ => continue,
        }
    }
    let reviews = GetReviewsResponse {
        completed_reviews,
        requested_reviews,
    };
    Ok(Json(json!(reviews)))
}

pub async fn reviews_get_by_id(
    Path(id): Path<String>,
    State(state): State<AppState>,
    Extension(user): Extension<User>,
) -> impl IntoResponse {
    let conn = state.db_pool;
    let query_result = fetch_review_by_id(conn, id).await;
    let review = query_result.unwrap();
    if review.is_empty() {
        Err((
            StatusCode::NOT_FOUND,
            Json(json!({"Description":"No review for that id"})),
        ))
    } else if review[0].submitted_by != user.id {
        Err((
            StatusCode::UNAUTHORIZED,
            Json(json!({"Description":"Only user that submitted review can view"})),
        ))
    } else {
        Ok(Json(json!({"Data":review})))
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
        ProjectReview,
        "SELECT * FROM project_reviews WHERE original_review_id = $1 and submitted_by = $2",
        id,
        user.id
    )
    .fetch_one(&conn)
    .await;

    if query_result.is_err() {
        return Err((
            StatusCode::NOT_FOUND,
            Json(
                json!({"Description": format!("No original review with id: {} for user {}", id, user.id)}),
            ),
        ));
    }

    let current_time = Utc::now().naive_utc();
    let query_result = sqlx::query_as!(
        ProjectReview,
        "UPDATE project_reviews SET status = $1, responses = $2, submitted_at = $3 WHERE original_review_id = $4 RETURNING *",
        "SUBMITTED",
        body.responses,
        current_time,
        id
    )
    .fetch_one(&conn)
    .await;

    match query_result {
        Ok(review) => Ok(Json(json!({
                            "Updated Data":review}))),
        Err(e) => Err((
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(json!({"Description": e.to_string()})),
        )),
    }
}

fn get_manager_schema_id(direct_report_schema_id: &str) -> String {
    match direct_report_schema_id {
        "endproj" => "endproj_manager".to_string(),
        "midproj" => "midproj_manager".to_string(),
        "ongoing" => "ongoing_manager".to_string(),
        _ => "Unknown".to_string(),
    }
}

pub async fn fetch_review_by_id(
    conn: Pool<Postgres>,
    review_id: String,
) -> Result<Vec<ProjectReview>, sqlx::Error> {
    sqlx::query_as!(
        ProjectReview,
        "SELECT * FROM project_reviews WHERE id = $1",
        review_id
    )
    .fetch_all(&conn)
    .await
}

pub async fn reviews_get_admin(
    State(state): State<AppState>,
    Extension(user): Extension<User>,
) -> impl IntoResponse {
    let user_role: UserRole = user.role.into();
    if user_role != UserRole::Admin {
        return Err((
            StatusCode::UNAUTHORIZED,
            Json(json!({"Description":"Only admin can access"})),
        ));
    }
    let conn = state.db_pool;
    let query_result = sqlx::query_as!(
        ProjectReviewWithProjectName,
        "SELECT pr.id, pr.organization_id, pr.submitted_by, pr.employee_name, pr.project_id, pr.status, pr.schema_id,
        pr.responses, pr.original_review_id, pr.created_at, pr.submitted_at, projects.name as project_name, projects.size as project_size, projects.description as project_description
        FROM project_reviews as pr LEFT JOIN projects on pr.project_id = projects.id",
    )
    .fetch_all(&conn)
    .await;
    if query_result.is_err() {
        return Err((
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(json!({"Description": "Failed to get values from the database"})),
        ));
    }
    let reviews = query_result.unwrap();
    if reviews.is_empty() {
        return Err((
            StatusCode::NOT_FOUND,
            Json(json!({"Description": "No values in the database"})),
        ));
    }

    let result: Vec<ProjectReviewWithProjectNameForAdmin> = reviews
        .iter()
        .filter(|review| review.original_review_id.is_none())
        .map(|user_review| {
            let counter_review = reviews
                .iter()
                .find(|&r| r.original_review_id == user_review.id)
                .cloned();
            ProjectReviewWithProjectNameForAdmin {
                id: user_review.id.clone(),
                organization_id: user_review.organization_id.clone(),
                submitted_by: user_review.submitted_by.clone(),
                employee_name: user_review.employee_name.clone(),
                project_id: user_review.project_id.clone(),
                project_name: user_review.project_name.clone(),
                project_description: user_review.project_description.clone(),
                project_size: user_review.project_size.unwrap(),
                status: user_review.status.clone(),
                schema_id: user_review.schema_id.clone(),
                responses: user_review.responses.clone(),
                counter_responses: counter_review
                    .map_or_else(|| json!({}), |r| r.responses.clone()),
                original_review_id: user_review.original_review_id.clone(),
                created_at: user_review.created_at,
                submitted_at: user_review.submitted_at,
            }
        })
        .collect();

    Ok(Json(json!(result)))
}

pub async fn count_reviews_manager(
    State(state): State<AppState>,
    Extension(user): Extension<User>,
) -> impl IntoResponse {
    let user_role: UserRole = user.role.into();
    if user_role != UserRole::Manager {
        return Err((
            StatusCode::UNAUTHORIZED,
            Json(json!({"Description":"Only manager can access"})),
        ));
    }
    let conn = state.db_pool;

    let query_result =
        sqlx::query_as!(CountReviews,"SELECT COUNT(*) as count, schema_id FROM project_reviews WHERE original_review_id IS NOT NULL GROUP BY schema_id")
            .fetch_all(&conn)
            .await;

    match query_result {
        Ok(review) => Ok(Json(json!({
                            "Data":review}))),
        Err(e) => Err((
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(json!({"Description": e.to_string()})),
        )),
    }
}

pub async fn count_reviews_employee(
    State(state): State<AppState>,
    Extension(user): Extension<User>,
) -> impl IntoResponse {
    let user_role: UserRole = user.role.into();
    if user_role != UserRole::Employee {
        return Err((
            StatusCode::UNAUTHORIZED,
            Json(json!({"Description":"Only employee can access"})),
        ));
    }
    let conn = state.db_pool;

    let query_result =
        sqlx::query_as!(CountReviews,
            "SELECT COUNT(*) as count, schema_id FROM project_reviews WHERE original_review_id IS NULL AND submitted_by = $1 GROUP BY schema_id ", 
            user.id)
            .fetch_all(&conn)
            .await;

    match query_result {
        Ok(review) => Ok(Json(json!({
                            "Data":review}))),
        Err(e) => Err((
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(json!({"Description": e.to_string()})),
        )),
    }
}
