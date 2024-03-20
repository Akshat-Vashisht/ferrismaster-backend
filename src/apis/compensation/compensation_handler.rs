use axum::extract::Path;
use axum::http::StatusCode;
use axum::Extension;
use axum::{extract::State, response::IntoResponse, Json};
use log::error;
use serde_json::json;
use sqlx::PgPool;

use crate::apis::compensation::compensation_models::{
    BudgetData, Compensation, CompensationResponse, Payband,
};
use crate::apis::scoring::scoring_model::EmployeeScore;
use crate::apis::user::user_handler::fetch_user_by_id;
use crate::apis::user::user_model::{User, UserRole};
use crate::AppState;

use statrs::distribution::ContinuousCDF;

pub async fn get_compensation(
    State(state): State<AppState>,
    Extension(user): Extension<User>,
) -> impl IntoResponse {
    let user_role: UserRole = user.role.into();
    if user_role != UserRole::Manager && user_role != UserRole::Employee {
        return Err((
            StatusCode::UNAUTHORIZED,
            Json(json!({"Description":"Only employee or manager can access"})),
        ));
    }
    let conn = state.db_pool;
    let organization_id = user.organization_id;
    let result = fetch_compensation_for_org(&conn, organization_id.clone()).await;
    match result {
        Ok(compensations) => {
            if compensations.is_empty() {
                return Err((
                    StatusCode::NOT_FOUND,
                    Json(
                        json!({"Description":format!("No compensation found for organization {} for user {}", &organization_id , &user.id)}),
                    ),
                ));
            }
            Ok(Json(json!({"Description":compensations})))
        }
        Err(e) => Err((
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(json!({"Description":e.to_string()})),
        )),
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
            Ok(Json(json!({"Description":comp})))
        }
        Err(sqlx::Error::RowNotFound) => Err((
            StatusCode::NOT_FOUND,
            Json(json!({"Description":"Not Found"})),
        )),
        Err(e) => Err((
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(json!({"Description":e.to_string()})),
        )),
    }
}

pub async fn get_comp_data_for_user(
    conn: &PgPool,
    user_id: &str,
    organization_id: &str,
) -> Result<(Compensation, Option<Payband>), sqlx::Error> {
    let compensation = fetch_compensation_by_user_id(conn, user_id, organization_id).await?;
    match fetch_paybands_for_user(conn, organization_id, user_id).await {
        Ok(paybands) if !paybands.is_empty() => {
            // Safe to access the first element since we now know the vector isn't empty
            Ok((compensation, Some(paybands[0].clone())))
        },
        Ok(_) => {
            // Handle the case where `paybands` is empty
            // You might want to return an error or a default value
            error!("No paybands found for user: {}", user_id);
            Ok((compensation, None)) // Example handling by returning None
        },
        Err(e) => {
            // Handle the error case as before
            error!("Error getting paybands for user: {}", e);
            Err(e)
        },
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
            if paybands.is_empty() {
                return Err((
                    StatusCode::INTERNAL_SERVER_ERROR,
                    Json(json!({"Description":"Paybands array returned empty"})),
                ));
            }
            Ok(Json(json!({"Description":paybands})))
        }
        Err(e) => Err((
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(json!({"Description":e.to_string()})),
        )),
    }
}

pub async fn get_paybands_by_title(
    State(state): State<AppState>,
    Path(title): Path<String>,
    Extension(user): Extension<User>,
) -> impl IntoResponse {
    let conn = state.db_pool;
    let organization_id = user.organization_id;
    let result = fetch_paybands_by_title(&conn, &title, &organization_id).await;
    match result {
        Ok(paybands) => {
            if paybands.is_empty() {
                return Err((
                    StatusCode::NOT_FOUND,
                    Json(json!({"Description":format!("No payband found for title {}", &title)})),
                ));
            }
            Ok(Json(json!({"Description":paybands})))
        }
        Err(e) => Err((
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(json!({"Description":e.to_string()})),
        )),
    }
}

async fn fetch_budget_data(
    conn: &PgPool,
    organization_id: String,
) -> Result<
    Vec<(
        User,
        Option<User>,
        Option<Compensation>,
        Option<EmployeeScore>,
    )>,
    sqlx::Error,
> {
    let query_result = sqlx::query!(
        r#"
        SELECT
    u1.id AS user_id, u1.first_name AS user_first_name, u1.last_name AS user_last_name, u1.email AS user_email,
    u1.password AS user_password, u1.organization_id AS user_organization_id, u1.role AS user_role, u1.title AS user_title,
    u1.manager_id AS user_manager_id, u1.created_at AS user_created_at,
    u2.id AS "manager_id?",
    u2.first_name AS "manager_first_name?", u2.last_name AS "manager_last_name?", u2.email AS "manager_email?",
    u2.password AS "manager_password?", u2.organization_id AS "manager_organization_id?", u2.role AS "manager_role?",
    u2.title AS "manager_title", u2.manager_id AS "manager_manager_id", u2.created_at AS "manager_created_at?",
    c.user_id AS "compensation_user_id?", c.organization_id AS "compensation_organization_id?", c.base_pay AS "compensation_base_pay?",
    c.variable_pay AS "compensation_variable_pay?", c.target_commissions AS "compensation_target_commissions?",
    c.created_at AS "compensation_created_at?", c.updated_at AS "compensation_updated_at?",
    es.organization_id AS "employee_score_organization_id?", es.employee_id AS "employee_score_employee_id?",
    es.score AS "employee_score_score?", es.replaceability_score AS "employee_score_replaceability_score?",
    es.updated_at AS "employee_score_updated_at?", es.created_at AS "employee_score_created_at?"
    FROM
    users u1
    LEFT JOIN
    users u2 ON u1.manager_id = u2.id
    LEFT JOIN
    compensation c ON u1.id = c.user_id AND c.organization_id = u1.organization_id
    LEFT JOIN
    employee_scores es ON u1.id = es.employee_id AND es.organization_id = u1.organization_id
    WHERE
    u1.organization_id = $1
        "#,
        organization_id,
    )
    .fetch_all(conn)
    .await?;

    let mut result = Vec::new();
    for record in query_result {
        let user = User {
            id: record.user_id,
            first_name: record.user_first_name,
            last_name: record.user_last_name,
            email: record.user_email,
            password: record.user_password,
            organization_id: record.user_organization_id,
            role: record.user_role,
            title: record.user_title,
            manager_id: record.user_manager_id,
            created_at: record.user_created_at,
        };

        let manager = if let (
            Some(id),
            Some(first_name),
            Some(last_name),
            Some(email),
            Some(password),
            Some(organization_id),
            Some(role),
            title,
            manager_id,
            Some(created_at),
        ) = (
            record.manager_id,
            record.manager_first_name,
            record.manager_last_name,
            record.manager_email,
            record.manager_password,
            record.manager_organization_id,
            record.manager_role,
            record.manager_title,
            record.manager_manager_id,
            record.manager_created_at,
        ) {
            Some(User {
                id,
                first_name,
                last_name,
                email,
                password,
                organization_id,
                role,
                title,
                manager_id,
                created_at,
            })
        } else {
            None
        };

        let compensation = if let (
            Some(user_id),
            Some(organization_id),
            Some(base_pay),
            variable_pay,
            target_commissions,
            Some(created_at),
            Some(updated_at),
        ) = (
            record.compensation_user_id,
            record.compensation_organization_id,
            record.compensation_base_pay,
            record.compensation_variable_pay,
            record.compensation_target_commissions,
            record.compensation_created_at,
            record.compensation_updated_at,
        ) {
            Some(Compensation {
                user_id,
                organization_id,
                base_pay,
                variable_pay,
                target_commissions,
                created_at,
                updated_at,
            })
        } else {
            None
        };

        let employee_score = if let (
            Some(organization_id),
            Some(employee_id),
            Some(score),
            replaceability_score,
            Some(updated_at),
            Some(created_at),
        ) = (
            record.employee_score_organization_id,
            record.employee_score_employee_id,
            record.employee_score_score,
            record.employee_score_replaceability_score,
            record.employee_score_updated_at,
            record.employee_score_created_at,
        ) {
            Some(EmployeeScore {
                organization_id,
                employee_id,
                score,
                replaceability_score,
                updated_at,
                created_at,
            })
        } else {
            None
        };

        result.push((user, manager, compensation, employee_score));
    }

    Ok(result)
}

pub async fn get_budget_data(
    State(state): State<AppState>,
    Extension(user): Extension<User>,
) -> impl IntoResponse {
    let conn = state.db_pool;
    let organization_id = user.organization_id;
    let user_role: UserRole = user.role.into();
    if user_role != UserRole::Admin {
        return Err((
            StatusCode::UNAUTHORIZED,
            Json(json!({"Description":"Only system admin or admin can access"})),
        ));
    }
    let result = fetch_budget_data(&conn, organization_id).await;

    match result {
        Ok(data) => {
            let resp: Vec<BudgetData> = data
                .iter()
                .map(|(user, manager_opt, comp_opt, score_opt)| {
                    let (base_pay, target_commissions, variable_pay) =
                        comp_opt.as_ref().map_or((None, None, None), |c| {
                            (
                                Some((c.base_pay as f64) / 100.0),
                                (c.target_commissions.map(|tc| (tc as f64) / 100.0)),
                                (c.variable_pay.map(|vp| (vp as f64) / 100.0)),
                            )
                        });
                    return BudgetData {
                        role: user.role.clone(),
                        title: user.title.clone(),
                        email: user.email.clone(),
                        first_name: user.first_name.clone(),
                        last_name: user.last_name.clone(),
                        manager_name: manager_opt
                            .as_ref()
                            .map(|m| format!("{} {}", m.first_name, m.last_name)),
                        base_pay,
                        target_commissions,
                        variable_pay,
                        score: score_opt.as_ref().map_or(0.0, |s| s.score),
                        replaceability_score: score_opt
                            .as_ref()
                            .and_then(|s| s.replaceability_score),
                    };
                })
                .collect();
            Ok(Json(json!({"Description":resp})))
        }
        Err(e) => Err((
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(json!({"Description":e.to_string()})),
        )),
    }
}
