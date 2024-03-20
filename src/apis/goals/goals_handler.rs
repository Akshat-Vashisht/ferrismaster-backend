use axum::extract::Path;
use axum::http::StatusCode;
use axum::Extension;
use axum::{extract::State, response::IntoResponse, Json};
use serde_json::json;
use sqlx::PgPool;
use uuid::Uuid;

use crate::apis::goals::goals_model::{CreateGoalRequest, InsertOrganizationGoal, OrganizationGoal, UpdateGoalRequest};
use crate::apis::user::user_model::{User, UserRole};
use crate::AppState;

pub async fn get_goals(
    State(state): State<AppState>,
    Extension(user): Extension<User>,
) -> impl IntoResponse {
    let conn = state.db_pool;
    let organization_id = user.organization_id;
    let query_result = fetch_goals(&conn, organization_id).await;

    match query_result {
        Ok(goals) => {
            if goals.is_empty() {
                return Err((
                    StatusCode::NOT_FOUND,
                    Json(json!({"Description": "No data found in database",
                    })),
                ));
            }
            Ok(Json(json!({"Data":goals})))
        }
        Err(e) => Err((
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(json!({"Description":e.to_string()})),
        )),
    }
}

pub async fn add_goal(
    State(state): State<AppState>,
    Extension(user): Extension<User>,
    Json(body): Json<CreateGoalRequest>,
) -> impl IntoResponse {
    let user_role: UserRole = user.role.into();
    if user_role != UserRole::Admin {
        return Err((
            StatusCode::UNAUTHORIZED,
            Json(json!({"Description":"Only admin can access"})),
        ));
    }
    let conn = state.db_pool;
    let organization_id = &user.organization_id;
    let id = &Uuid::new_v4().to_string();
    let insert_goal_req = InsertOrganizationGoal {
        id,
        organization_id,
        name: &body.name,
        description: &body.description,
        status: &1,
    };

    let result = insert_goal(&conn, insert_goal_req).await;

    match result {
        Ok(organization_goal) => Ok(Json(json!({"Data":organization_goal}))),
        Err(e) => Err((
            StatusCode::INTERNAL_SERVER_ERROR,
            (Json(json!({"Description": e.to_string()}))),
        )),
    }
}

pub async fn get_goal_by_id(
    State(state): State<AppState>,
    Extension(user): Extension<User>,
    Path(goal_id): Path<String>,
) -> impl IntoResponse {
    let conn = state.db_pool;
    let organization_id = user.organization_id;
    let query_result = fetch_goal_by_id(&conn, organization_id, goal_id.clone()).await;

    match query_result {
        Ok(goals) => Ok(Json(json!({"Data":goals}))),
        Err(e) => Err((
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(json!({"Description":e.to_string()})),
        )),
    }
}

pub async fn insert_goal(
    conn: &PgPool,
    item: InsertOrganizationGoal<'_>,
) -> Result<OrganizationGoal, sqlx::Error> {
    sqlx::query_as!(
        OrganizationGoal,
        "INSERT INTO organization_goals VALUES ($1,$2,$3,$4,$5) RETURNING *",
        item.id,
        item.organization_id,
        item.name,
        item.description,
        item.status,
    )
    .fetch_one(conn)
    .await
}

pub async fn fetch_goals(
    conn: &PgPool,
    organization_id: String,
) -> Result<Vec<OrganizationGoal>, sqlx::Error> {
    sqlx::query_as!(
        OrganizationGoal,
        "SELECT * FROM organization_goals WHERE organization_id = $1",
        organization_id
    )
    .fetch_all(conn)
    .await
}

pub async fn fetch_goal_by_id(
    conn: &PgPool,
    organization_id: String,
    goal_id: String,
) -> Result<OrganizationGoal, sqlx::Error> {
    sqlx::query_as!(
        OrganizationGoal,
        "SELECT * FROM organization_goals WHERE organization_id = $1 AND id = $2",
        organization_id,
        goal_id
    )
    .fetch_one(conn)
    .await
}

pub async fn update_goal(
    State(state): State<AppState>,
    Extension(user): Extension<User>,
    Path(goal_id): Path<String>,
    Json(body): Json<UpdateGoalRequest>,
) -> impl IntoResponse {
    let conn = state.db_pool;
    let user_role: UserRole = user.role.into();
    if user_role != UserRole::Admin {
        return Err((
            StatusCode::UNAUTHORIZED,
            Json(json!({"Description":"Only admin can access"})),
        ));
    }

    let update_result = sqlx::query_as!(
    OrganizationGoal, // Make sure OrganizationGoal derives Serialize
    "UPDATE organization_goals SET name = COALESCE($1, name), description = COALESCE($2, description) WHERE id = $3 AND organization_id = $4 RETURNING *",
    body.name,
    body.description,
    goal_id,
    user.organization_id
)
        .fetch_one(&conn)
        .await;

    match update_result {
        Ok(goal) => Ok(Json(json!({"Data": goal}))),
        Err(e) => Err((
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(json!({"Description":e.to_string()})),
        )),
    }
}
