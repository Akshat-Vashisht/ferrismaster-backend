use axum::extract::Path;
use axum::http::StatusCode;
use axum::Extension;
use axum::{extract::State, response::IntoResponse, Json};
use serde_json::json;
use sqlx::PgPool;
use uuid::Uuid;

use crate::apis::projects::projects_model::{CreateProjectRequest, OrganizationProject};
use crate::apis::user::user_model::User;
use crate::AppState;

use super::projects_model::InsertOrganizationProject;

pub async fn get_projects(
    State(state): State<AppState>,
    Extension(user): Extension<User>,
) -> impl IntoResponse {
    let conn = state.db_pool;
    let organization_id = user.organization_id;
    let query_result = fetch_projects(&conn, organization_id).await;
    match query_result {
        Ok(projects) => {
            if projects.is_empty() {
                return Err((
                    StatusCode::NOT_FOUND,
                    Json(json!({"Description": "No data found in database",
                    })),
                ));
            }
            Ok(Json(json!({"Data":projects})))
        }
        Err(e) => Err((
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(json!({"Description":e.to_string()})),
        )),
    }
}

pub async fn add_project(
    State(state): State<AppState>,
    Extension(user): Extension<User>,
    Json(body): Json<CreateProjectRequest>,
) -> impl IntoResponse {
    let conn = state.db_pool;
    let id = &Uuid::new_v4().to_string();
    let organization_id = &user.organization_id;
    let insert_project_req = InsertOrganizationProject {
        id,
        organization_id,
        name: &body.name,
        description: &body.description,
        size: &body.size,
    };

    let result = insert_project(&conn, insert_project_req).await;

    match result {
        Ok(project) => Ok(Json(json!({"Data":project}))),
        Err(e) => Err((
            StatusCode::INTERNAL_SERVER_ERROR,
            (Json(json!({"Description": e.to_string()}))),
        )),
    }
}

pub async fn get_project_by_id(
    State(state): State<AppState>,
    Extension(user): Extension<User>,
    Path(project_id): Path<String>,
) -> impl IntoResponse {
    let conn = state.db_pool;
    let organization_id = user.organization_id;
    let query_result = fetch_project_by_id(&conn, organization_id, project_id.clone()).await;

    match query_result {
        Ok(projects) => {
            if projects.is_empty() {
                return Err((
                    StatusCode::NOT_FOUND,
                    Json(
                        json!({"Description": format!("No project with id {}",project_id),
                        }),
                    ),
                ));
            }
            Ok(Json(json!({"Data":projects})))
        }
        Err(e) => Err((
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(json!({"Description":e.to_string()})),
        )),
    }
}

pub async fn fetch_projects(
    conn: &PgPool,
    organization_id: String,
) -> Result<Vec<OrganizationProject>, sqlx::Error> {
    sqlx::query_as!(
        OrganizationProject,
        "SELECT * FROM PROJECTS WHERE organization_id = $1",
        organization_id
    )
    .fetch_all(conn)
    .await
}

pub async fn insert_project(
    conn: &PgPool,
    item: InsertOrganizationProject<'_>,
) -> Result<OrganizationProject, sqlx::Error> {
    sqlx::query_as!(
        OrganizationProject,
        "INSERT INTO projects VALUES ($1, $2, $3, $4, $5) RETURNING *",
        item.id,
        item.name,
        item.description,
        item.size,
        item.organization_id
    )
    .fetch_one(conn)
    .await
}

pub async fn fetch_project_by_id(
    conn: &PgPool,
    organization_id: String,
    goal_id: String,
) -> Result<Vec<OrganizationProject>, sqlx::Error> {
    sqlx::query_as!(
        OrganizationProject,
        "SELECT * FROM projects WHERE organization_id = $1 AND id = $2",
        organization_id,
        goal_id
    )
    .fetch_all(conn)
    .await
}
