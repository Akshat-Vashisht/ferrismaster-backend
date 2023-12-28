use axum::extract::Path;
use axum::Extension;
use axum::{extract::State, response::IntoResponse, Json};
use log::error;
use serde_json::json;
use sqlx::PgPool;

use crate::apis::compensation::compensation_models::{Compensation, CompensationResponse, Payband};
use crate::apis::user::user_handler::fetch_user_by_id;
use crate::apis::user::user_model::User;
use crate::AppState;

use statrs::distribution::ContinuousCDF;

pub async fn get_compensation(
    State(state): State<AppState>,
    Extension(user): Extension<User>,
) -> impl IntoResponse {
    let conn = state.db_pool;
    let organization_id = user.organization_id;
    let result = fetch_compensation_for_org(&conn, organization_id.clone()).await;
    match result {
        Ok(compensations) => {
            if compensations.len() < 1 {
                return Json(
                    json!({"Status":"Failed", "Description":format!("No compensation found for organization {} for user {}", &organization_id , &user.id)}),
                );
            }
            Json(json!({"Status":"Success", "Description":compensations}))
        }
        Err(e) => Json(json!({"Status":"Failed","Description":e.to_string()})),
    }
}

async fn fetch_compensation_for_org(
    conn: &PgPool,
    organization_id: String,
) -> Result<Vec<Compensation>, sqlx::Error> {
    sqlx::query_as!(
        Compensation,
        "SELECT * FROM compensation WHERE organization_id = $1",
        organization_id
    )
    .fetch_all(conn)
    .await
}

pub async fn get_compensation_by_user_id(
    State(state): State<AppState>,
    Extension(user): Extension<User>,
) -> impl IntoResponse {
    let conn = state.db_pool;
    let organization_id = user.organization_id.clone();
    let user_id = user.id.clone();

    let result = get_comp_data_for_user(&conn, &user_id, &organization_id).await;

    match result {
        Ok((compensation, payband_opt)) => {
            let percentile = match &payband_opt {
                Some(pb) => {
                    let sd = (((pb.mid - pb.low) as f64 / 0.675)
                        + ((pb.high - pb.mid) as f64 / 0.675))
                        / 2.0;
                    match statrs::distribution::Normal::new(pb.mid as f64, sd) {
                        Ok(norm) => Some(norm.cdf(compensation.base_pay as f64)),
                        Err(e) => {
                            error!("Error getting normal function: {}", e);
                            None
                        }
                    }
                }
                None => None,
            };
            let comp = CompensationResponse {
                user_id: compensation.user_id.clone(),
                organization_id: compensation.organization_id.clone(),
                base_pay: (compensation.base_pay as f64) / 100.0,
                payband: payband_opt,
                percentile,
                variable_pay: compensation.variable_pay.map(|vp| (vp as f64) / 100.0),
                target_commissions: compensation
                    .target_commissions
                    .map(|tc| (tc as f64) / 100.0),
                created_at: compensation.created_at,
                updated_at: compensation.updated_at,
            };
            Json(json!({"Status":"Success","Description":comp}))
        }
        Err(sqlx::Error::RowNotFound) => Json(json!({"Status":"Failed","Description":"Not Found"})),
        Err(e) => Json(json!({"Status":"Failed","Description":e.to_string()})),
    }
}

pub async fn get_comp_data_for_user(
    conn: &PgPool,
    user_id: &str,
    organization_id: &str,
) -> Result<(Compensation, Option<Payband>), sqlx::Error> {
    let compensation = fetch_compensation_by_user_id(conn, user_id, organization_id).await?;
    match fetch_paybands_for_user(conn, organization_id, user_id).await {
        Ok(paybands) => Ok((compensation, Some(paybands[0].clone()))),
        Err(e) => {
            error!("Error getting paybands for user: {}", e);
            Ok((compensation, None))
        }
    }
}

async fn fetch_compensation_by_user_id(
    conn: &PgPool,
    user_id: &str,
    organization_id: &str,
) -> Result<Compensation, sqlx::Error> {
    sqlx::query_as!(
        Compensation,
        "SELECT * FROM compensation WHERE user_id = $1 AND organization_id = $2",
        user_id,
        organization_id
    )
    .fetch_one(conn)
    .await
}

async fn fetch_paybands_for_user(
    conn: &PgPool,
    organization_id: &str,
    user_id: &str,
) -> Result<Vec<Payband>, sqlx::Error> {
    let user = fetch_user_by_id(conn, organization_id, user_id).await?;
    if user.title.is_none() {
        error!("User has no title to look up payband");
        return Err(sqlx::Error::RowNotFound);
    }
    fetch_paybands_by_title(conn, user.title.as_ref().unwrap(), organization_id).await
}

async fn fetch_paybands_by_title(
    conn: &PgPool,
    title: &str,
    organization_id: &str,
) -> Result<Vec<Payband>, sqlx::Error> {
    sqlx::query_as!(
        Payband,
        "SELECT * FROM paybands WHERE title = $1 AND organization_id = $2",
        title,
        organization_id
    )
    .fetch_all(conn)
    .await
}

pub async fn get_paybands(
    State(state): State<AppState>,
    Extension(user): Extension<User>,
) -> impl IntoResponse {
    let conn = state.db_pool;
    let organization_id = user.organization_id;
    let user_id = user.id;
    let result = fetch_paybands_for_user(&conn, &organization_id, &user_id).await;
    match result {
        Ok(paybands) => {
            if paybands.len() < 1 {
                return Json(
                    json!({"Status":"Failed","Description":"Paybands array returned empty"}),
                );
            }
            Json(json!({"Status":"Success","Description":paybands}))
        }
        Err(e) => Json(json!({"Status":"Failed","Description":e.to_string()})),
    }
}

pub async fn get_paybands_by_title(
    State(state): State<AppState>,
    Path(title): Path<String>,
    Extension(user): Extension<User>,
) -> impl IntoResponse {
    let conn = state.db_pool;
    let organization_id = user.id;
    let result = fetch_paybands_by_title(&conn, &title, &organization_id).await;
    match result {
        Ok(paybands) => {
            if paybands.len() < 1 {
                return Json(
                    json!({"Status":"Failed","Description":format!("No payband found for title {}", &title)}),
                );
            }
            Json(json!({"Status":"Success","Description":paybands}))
        }
        Err(e) => Json(json!({"Status":"Failed","Description":e.to_string()})),
    }
}
