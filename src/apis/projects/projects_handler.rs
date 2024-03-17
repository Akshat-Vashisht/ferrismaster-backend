use axum::extract::Path;
use axum::http::StatusCode;
use axum::Extension;
use axum::{extract::State, response::IntoResponse, Json};
use serde_json::json;
use sqlx::PgPool;
use uuid::Uuid;

use crate::apis::goals::goals_handler::fetch_goal_by_id;
use crate::apis::projects::projects_model::{CreateProjectRequest, OrganizationProject};
use crate::apis::user::user_model::{User, UserRole};
use crate::AppState;

use super::projects_model::{InsertOrganizationProject, OrganizationProjectWithId};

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
                    Json(json!({"Description": "No data found in database"})),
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
    let user_role: UserRole = user.role.into();
    if user_role != UserRole::Manager {
        return Err((
            StatusCode::UNAUTHORIZED,
            Json(json!({"Description":"Only manager can access"})),
        ));
    }
    let conn = state.db_pool;
    let id = &Uuid::new_v4().to_string();
    let organization_id = &user.organization_id;
    let created_by_id = &user.id;
    let created_by = user.first_name + " " + &user.last_name;
    let goal = fetch_goal_by_id(&conn, organization_id.to_string(), body.goal_id.clone()).await;

    if goal.is_err() {
        return Err((
            StatusCode::INTERNAL_SERVER_ERROR,
            (Json(
                json!({"Description": "Failed", "Help":"A goal needs to be created before creating a review"}),
            )),
        ));
    };

    let insert_project_req = InsertOrganizationProject {
        id,
        organization_id,
        name: &body.name,
        description: &body.description,
        size: &body.size,
        created_by_id,
        created_by_full_name: &created_by,
        goal_id: &body.goal_id,
        goal_name: &goal.unwrap().name,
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
        Ok(projects) => Ok(Json(json!({"Data":projects}))),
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
        r#"SELECT p.id, p.name, p.description, p.size, p.organization_id, p.created_by_id, p.goal_id, g.name as "goal_name", 'u.first_name' || ' ' || 'u.last_name' as "created_by_full_name" FROM projects p 
        LEFT JOIN organization_goals g ON g.id = p.goal_id 
        LEFT JOIN users u on u.id = p.created_by_id
        WHERE p.organization_id = $1"#,
        organization_id,
    )
    .fetch_all(conn)
    .await
}

pub async fn insert_project(
    conn: &PgPool,
    item: InsertOrganizationProject<'_>,
) -> Result<OrganizationProjectWithId, sqlx::Error> {
    sqlx::query_as!(
        OrganizationProjectWithId,
        "INSERT INTO projects VALUES ($1, $2, $3, $4, $5, $6, $7) RETURNING *",
        item.id,
        item.name,
        item.description,
        item.size,
        item.organization_id,
        item.created_by_id,
        item.goal_id,
    )
    .fetch_one(conn)
    .await
}

pub async fn fetch_project_by_id(
    conn: &PgPool,
    organization_id: String,
    project_id: String,
) -> Result<OrganizationProject, sqlx::Error> {
    sqlx::query_as!(
        OrganizationProject,
        r#"SELECT p.id, p.name, p.description, p.size, p.organization_id, p.created_by_id, p.goal_id, g.name as "goal_name", 'u.first_name' || ' ' || 'u.last_name' as "created_by_full_name" FROM projects p 
        LEFT JOIN organization_goals g ON g.id = p.goal_id 
        LEFT JOIN users u on u.id = p.created_by_id
        WHERE p.organization_id = $1
        AND p.id = $2"#,
        organization_id,
        project_id
    )
    .fetch_one(conn)
    .await
}
