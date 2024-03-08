use std::collections::{hash_map, HashMap};

use axum::http::StatusCode;
use axum::Extension;
use axum::{extract::State, response::IntoResponse, Json};
use chrono::Utc;
use log::error;
use serde_json::json;
use sqlx::{PgPool, Row};

use crate::apis::projects::projects_handler::fetch_project_by_id;
use crate::apis::reviews::reviews_handler::fetch_review_by_id;
use crate::apis::reviews::reviews_model::ProjectReview;
use crate::apis::scoring::review_scoring::calculate_scores_for_reviews;
use crate::apis::scoring::scoring_model::{
    EmployeeScore, InsertEmployeeScore, InsertProjectReviewScore, PerformanceSummary,
    PerformanceUser, ProjectReviewScore, ProjectSizeReviewSummary, ReviewSummary, TestModel,
};
use crate::apis::user::user_model::{User, UserRole};
use crate::AppState;

const EXISTENTIAL_WEIGHT: f64 = 20.0;
const LARGE_WEIGHT: f64 = 10.0;
const MEDIUM_WEIGHT: f64 = 5.0;
const SMALL_WEIGHT: f64 = 1.0;

trait RoundTwo {
    fn round_two(self) -> Self;
}

impl RoundTwo for f64 {
    fn round_two(self) -> Self {
        (100.0 * self).round() / 100.0
    }
}

pub async fn get_unscored(State(state): State<AppState>) -> impl IntoResponse {
    let conn = state.db_pool;
    let res = fetch_unscored_completed_reviews(conn).await;

    match res {
        Ok(r) => {
            if r.is_empty() {
                return Err((
                    StatusCode::NOT_FOUND,
                    Json(json!({ "Description": "No completed unscored review found"})),
                ));
            };
            Ok(Json(json!({"Data": r})))
        }
        Err(e) => Err((
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(json!({"Description": e.to_string()})),
        )),
    }
}

async fn fetch_unscored_completed_reviews(conn: PgPool) -> Result<Vec<TestModel>, sqlx::Error> {
    sqlx::query_as!(
        TestModel,
        "WITH completed_reviews AS (
            SELECT * 
            FROM project_reviews
            WHERE original_review_id IS NOT NULL
            AND submitted_at IS NOT NULL
        ) SELECT cr.*, prs.user_id, prs.employee_review_id, prs.manager_review_id, prs.score FROM completed_reviews cr
        LEFT JOIN project_review_scores prs
        ON (cr.id = manager_review_id
            or cr.id = employee_review_id)
        WHERE prs.employee_review_id IS NULL;"
    )
    .fetch_all(&conn)
    .await
}

pub async fn add_score_for_completed_reviews(State(state): State<AppState>) -> impl IntoResponse {
    let conn = state.db_pool;
    let res = fetch_unscored_completed_reviews(conn.clone()).await;

    match res {
        Ok(manager_reviews) => {
            let mut scores = vec![];
            for manager_review in manager_reviews.iter() {
                let conn_clone = conn.clone();

                let employee_reviews = fetch_review_by_id(
                    conn_clone,
                    manager_review.original_review_id.clone().unwrap(),
                )
                .await
                .unwrap();
                // Error should most likely not occur here

                for employee_review in employee_reviews {
                    let (employee_score, manager_score) =
                        calculate_scores_for_reviews(&employee_review, manager_review);

                    let project = fetch_project_by_id(
                        &conn,
                        employee_review.organization_id.clone(),
                        employee_review.project_id,
                    )
                    .await
                    .unwrap();

                    let _ = insert_review_score(
                        conn.clone(),
                        InsertProjectReviewScore {
                            employee_review_id: &employee_review.id,
                            manager_review_id: &manager_review.id,
                            score: employee_score,
                            project_name: project.name.clone(),
                            project_description: project.description.clone(),
                            project_size: project.size,
                            organization_id: &employee_review.organization_id,
                            user_id: &employee_review.submitted_by,
                        },
                    )
                    .await;

                    let _ = insert_review_score(
                        conn.clone(),
                        InsertProjectReviewScore {
                            employee_review_id: &employee_review.id,
                            manager_review_id: &manager_review.id,
                            score: manager_score,
                            project_name: project.name,
                            project_description: project.description,
                            project_size: project.size,
                            organization_id: &employee_review.organization_id,
                            user_id: &manager_review.submitted_by,
                        },
                    )
                    .await;
                    scores.push(employee_score);
                    scores.push(manager_score);
                }
            }
            if scores.is_empty() {
                return Err((
                    StatusCode::NOT_FOUND,
                    Json(
                        json!({"Description":"Scores array returned empty", "Help":"Try checking if there are unscored reviews or not"}),
                    ),
                ));
            }
            Ok(Json(json!({"Description": scores})))
        }
        Err(e) => Err((
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(json!({"Description": e.to_string()})),
        )),
    }
}

async fn insert_review_score(
    conn: PgPool,
    item: InsertProjectReviewScore<'_>,
) -> Result<Vec<ProjectReviewScore>, sqlx::Error> {
    sqlx::query_as!(
        ProjectReviewScore,
        "INSERT INTO project_review_scores VALUES ($1, $2, $3, $4, $5, $6, $7, $8) RETURNING *",
        item.organization_id,
        item.user_id,
        item.employee_review_id,
        item.manager_review_id,
        item.score,
        item.project_name,
        item.project_description,
        item.project_size,
    )
    .fetch_all(&conn)
    .await
}

fn get_project_size_weight(project_size: &i32) -> f64 {
    match project_size {
        1 => EXISTENTIAL_WEIGHT,
        2 => LARGE_WEIGHT,
        3 => MEDIUM_WEIGHT,
        4 => SMALL_WEIGHT,
        _ => {
            error!("Unexpected project size {}", project_size);
            0.0
        }
    }
}

struct PerformanceData {
    pub first_name: String,
    pub last_name: String,
    pub title: Option<String>,
    pub score: f64,
    pub replaceability_score: Option<f64>,
    pub review_scores: Vec<ProjectReviewScore>,
}

fn calculate_employee_score(review_scores: &Vec<&ProjectReviewScore>) -> f64 {
    let mut score_sum = 0.0;
    let mut weight_sum = 0.0;

    for rs in review_scores {
        match rs.project_size {
            1 => {
                score_sum += rs.score * EXISTENTIAL_WEIGHT;
                weight_sum += EXISTENTIAL_WEIGHT;
            }
            2 => {
                score_sum += rs.score * LARGE_WEIGHT;
                weight_sum += LARGE_WEIGHT;
            }
            3 => {
                score_sum += rs.score * MEDIUM_WEIGHT;
                weight_sum += MEDIUM_WEIGHT;
            }
            4 => {
                score_sum += rs.score * SMALL_WEIGHT;
                weight_sum += SMALL_WEIGHT;
            }
            _ => {
                error!("Unexpected project size {}", rs.project_size);
            }
        }
    }

    (score_sum / weight_sum).round_two()
}

async fn calculate_replaceability_score(
    reviews: &[&ProjectReview],
    conn: &PgPool,
    organization_id: String,
) -> f64 {
    let mut project_reviews = reviews.to_owned();
    project_reviews.sort_by(|a, b| b.submitted_at.cmp(&a.submitted_at));

    let mut recent_count = 0;
    let mut recent_weight = 0.0;
    let mut recent_total = 0.0;
    let mut total_weight = 0.0;
    let mut total = 0.0;

    for review in project_reviews.iter() {
        let r_score_opt: Option<f64> = match review.responses.get("employeeSubstituteScore") {
            Some(serde_json::Value::Number(s)) => s.as_f64(),
            _ => None,
        };

        if let Some(r_score) = r_score_opt {
            let diff = Utc::now()
                .signed_duration_since(review.submitted_at.unwrap_or_default().and_utc())
                .num_days();
            let days_in_a_year = 365;
            let project =
                fetch_project_by_id(conn, organization_id.clone(), review.project_id.clone())
                    .await
                    .unwrap();
            let weight = get_project_size_weight(&project.size);
            if diff < days_in_a_year && recent_count < 5 {
                recent_count += 1;
                recent_weight += weight;
                recent_total += weight * r_score;
            }

            total_weight += weight;
            total += weight * r_score;
        };
    }
    (total / total_weight) + (recent_total / recent_weight)
}

pub async fn fetch_employee_review_scores(
    conn: PgPool,
) -> Result<
    Vec<(
        ProjectReviewScore,
        Option<ProjectReview>,
        Option<ProjectReview>,
    )>,
    sqlx::Error,
> {
    // TODO: Find a simplified way to perform this
    let query_result = sqlx::query!(
        "
        SELECT 
               prs.organization_id AS prs_organization_id, prs.user_id AS prs_user_id, prs.employee_review_id AS prs_employee_review_id,
               prs.manager_review_id AS prs_manager_review_id, prs.score AS prs_score, prs.project_name AS prs_project_name, prs.project_description AS prs_project_description , prs.project_size AS prs_project_size, prs.created_at AS prs_created_at, er.id AS er_id, er.organization_id AS er_organization_id, er.submitted_by AS er_submitted_by, er.employee_name AS er_employee_name, er.project_id AS er_project_id, er.status AS er_status, er.schema_id AS er_schema_id, er.responses AS er_responses, er.original_review_id AS er_original_review_id, er.created_at AS er_created_at, er.submitted_at AS er_submitted_at, mr.id AS mr_id, mr.organization_id AS mr_organization_id, mr.submitted_by AS mr_submitted_by, mr.employee_name AS mr_employee_name, mr.project_id AS mr_project_id, mr.status AS mr_status, mr.schema_id AS mr_schema_id, mr.responses AS mr_responses, mr.original_review_id AS mr_original_review_id, mr.created_at AS mr_created_at, mr.submitted_at AS mr_submitted_at
        FROM project_review_scores prs
        LEFT JOIN project_reviews er ON prs.employee_review_id = er.id
        LEFT JOIN project_reviews mr ON prs.manager_review_id = mr.id
        "
    )
    .fetch_all(&conn)
    .await?;

    let mut result = Vec::new();

    for record in query_result {
        let prs = ProjectReviewScore {
            organization_id: record.prs_organization_id,
            user_id: record.prs_user_id,
            employee_review_id: record.prs_employee_review_id,
            manager_review_id: record.prs_manager_review_id,
            score: record.prs_score,
            project_name: record.prs_project_name,
            project_description: record.prs_project_description,
            project_size: record.prs_project_size,
            created_at: record.prs_created_at,
        };

        let er = if let (
            Some(id),
            Some(organization_id),
            Some(submitted_by),
            Some(employee_name),
            Some(project_id),
            Some(status),
            Some(schema_id),
            Some(responses),
            original_review_id,
            Some(created_at),
            submitted_at,
        ) = (
            record.er_id,
            record.er_organization_id,
            record.er_submitted_by,
            record.er_employee_name,
            record.er_project_id,
            record.er_status,
            record.er_schema_id,
            record.er_responses,
            record.er_original_review_id,
            record.er_created_at,
            record.er_submitted_at,
        ) {
            Some(ProjectReview {
                id,
                organization_id,
                submitted_by,
                employee_name,
                project_id,
                status,
                schema_id,
                responses,
                original_review_id,
                created_at,
                submitted_at,
            })
        } else {
            None
        };

        let mr = if let (
            Some(id),
            Some(organization_id),
            Some(submitted_by),
            Some(employee_name),
            Some(project_id),
            Some(status),
            Some(schema_id),
            Some(responses),
            original_review_id,
            Some(created_at),
            submitted_at,
        ) = (
            record.mr_id,
            record.mr_organization_id,
            record.mr_submitted_by,
            record.mr_employee_name,
            record.mr_project_id,
            record.mr_status,
            record.mr_schema_id,
            record.mr_responses,
            record.mr_original_review_id,
            record.mr_created_at,
            record.mr_submitted_at,
        ) {
            Some(ProjectReview {
                id,
                organization_id,
                submitted_by,
                employee_name,
                project_id,
                status,
                schema_id,
                responses,
                original_review_id,
                created_at,
                submitted_at,
            })
        } else {
            None
        };

        result.push((prs, er, mr));
    }

    Ok(result)
}

pub async fn update_employee_scores(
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
    let organzation_id = user.organization_id;
    let employee_review_scores = fetch_employee_review_scores(conn.clone()).await;

    match employee_review_scores {
        Ok(review_scores_all_employees) => {
            let mut scores_by_employee = HashMap::<String, Vec<&ProjectReviewScore>>::new();
            let mut reviews_by_employee = HashMap::<String, Vec<&ProjectReview>>::new();
            for (review_score, review_opt, manager_review_opt) in review_scores_all_employees.iter()
            {
                let review = review_opt.as_ref().unwrap();
                let manager_review = manager_review_opt.as_ref().unwrap();
                if scores_by_employee.contains_key(&(review.submitted_by)) {
                    scores_by_employee
                        .get_mut(&(review.submitted_by))
                        .unwrap()
                        .push(review_score);
                } else {
                    scores_by_employee.insert(review.submitted_by.clone(), vec![review_score]);
                }
                if reviews_by_employee.contains_key(&(review.submitted_by)) {
                    reviews_by_employee
                        .get_mut(&(review.submitted_by))
                        .unwrap()
                        .push(manager_review);
                } else {
                    reviews_by_employee.insert(review.submitted_by.clone(), vec![manager_review]);
                }
            }

            let mut scores_to_insert: Vec<InsertEmployeeScore> = vec![];

            for (employee_id, review_scores) in scores_by_employee.iter() {
                let score = calculate_employee_score(review_scores);
                let replaceability_score = calculate_replaceability_score(
                    reviews_by_employee.get(employee_id).unwrap(),
                    &conn,
                    organzation_id.clone(),
                )
                .await;
                scores_to_insert.push(InsertEmployeeScore {
                    organization_id: review_scores[0].organization_id.clone(),
                    employee_id: employee_id.clone(),
                    score,
                    replaceability_score,
                });
            }

            let res = upsert_employee_scores(&conn, scores_to_insert).await;
            match res {
                Ok(inserted_scores) => Ok(Json(json!({"Data": inserted_scores}))),
                Err(e) => Err((
                    StatusCode::INTERNAL_SERVER_ERROR,
                    Json(json!({"Description": e.to_string()})),
                )),
            }
        }
        Err(e) => Err((
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(json!({"Description": e.to_string()})),
        )),
    }
}

async fn upsert_employee_scores(
    conn: &PgPool,
    scores: Vec<InsertEmployeeScore>,
) -> Result<Vec<InsertEmployeeScore>, sqlx::Error> {
    let organization_id = scores
        .iter()
        .map(|score| score.organization_id.clone())
        .collect::<Vec<String>>();

    let employee_id = scores
        .iter()
        .map(|score| score.employee_id.clone())
        .collect::<Vec<String>>();

    let score = scores.iter().map(|score| score.score).collect::<Vec<f64>>();

    let replaceability_score = scores
        .iter()
        .map(|score| score.replaceability_score)
        .collect::<Vec<f64>>();

    let all_res = sqlx::query(
        "INSERT INTO employee_scores (organization_id, employee_id, score, replaceability_score)
    SELECT * FROM UNNEST($1::text[], $2::text[], $3::float[], $4::float[])
    ON CONFLICT ON CONSTRAINT employee_scores_pkey
    DO UPDATE SET
        score = EXCLUDED.score,
        replaceability_score = EXCLUDED.replaceability_score,
		updated_at = EXCLUDED.updated_at RETURNING *",
    )
    .bind(&organization_id)
    .bind(&employee_id)
    .bind(&score)
    .bind(&replaceability_score);

    let insert_employee_scores: Vec<InsertEmployeeScore> = all_res
        .map(|row| InsertEmployeeScore {
            organization_id: row.get("organization_id"),
            employee_id: row.get("employee_id"),
            score: row.get("score"),
            replaceability_score: row.get("replaceability_score"),
        })
        .fetch_all(conn)
        .await?;

    Ok(insert_employee_scores)
}

async fn fetch_summary_data(
    conn: &PgPool,
    organization_id: String,
    user_id: String,
) -> Result<Vec<(PerformanceUser, ProjectReviewScore, EmployeeScore)>, sqlx::Error> {
    let query_result = sqlx::query!(
        "
        SELECT
            u.id AS user_id, u.first_name, u.last_name, u.email, u.organization_id AS u_organization_id,
            u.role, u.title, u.manager_id, u.created_at AS u_created_at,
            prs.organization_id AS prs_organization_id, prs.user_id AS prs_user_id, prs.employee_review_id AS prs_employee_review_id,
            prs.manager_review_id AS prs_manager_review_id, prs.project_name AS prs_project_name, prs.project_description AS prs_project_description, prs.project_size AS prs_project_size , prs.score AS prs_score, prs.created_at AS prs_created_at,
            es.organization_id AS es_organization_id, es.employee_id AS es_employee_id, es.score AS es_score,
            es.replaceability_score AS es_replaceability_score, es.updated_at AS es_updated_at, es.created_at AS es_created_at
        FROM 
            users u
            LEFT JOIN project_review_scores prs ON u.id = prs.user_id AND prs.organization_id = u.organization_id
            LEFT JOIN employee_scores es ON u.id = es.employee_id AND es.organization_id = u.organization_id
        WHERE
            u.organization_id = $1
            AND u.id = $2
            AND u.manager_id is not NULL
        "
        // u.manager_id is a workaround to only have a person with a manager get the review
        ,
        organization_id,
        user_id,
    )
    .fetch_all(conn)
    .await?;

    let mut result = Vec::new();

    for record in query_result {
        let user = PerformanceUser {
            id: record.user_id,
            first_name: record.first_name,
            last_name: record.last_name,
            email: record.email,
            organization_id: record.u_organization_id,
            role: record.role,
            title: record.title,
            manager_id: record.manager_id,
            created_at: record.u_created_at,
        };

        let prs = ProjectReviewScore {
            organization_id: record.prs_organization_id,
            user_id: record.prs_user_id,
            employee_review_id: record.prs_employee_review_id,
            manager_review_id: record.prs_manager_review_id,
            score: record.prs_score,
            project_name: record.prs_project_name,
            project_description: record.prs_project_description,
            project_size: record.prs_project_size,
            created_at: record.prs_created_at,
        };

        let es = EmployeeScore {
            organization_id: record.es_organization_id,
            employee_id: record.es_employee_id,
            score: record.es_score,
            replaceability_score: record.es_replaceability_score,
            updated_at: record.es_updated_at,
            created_at: record.es_created_at,
        };

        result.push((user, prs, es));
    }
    Ok(result)
}

pub async fn get_performance_summary(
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
    let organization_id = user.organization_id;
    let user_id = user.id;

    let result = fetch_summary_data(&conn, organization_id, user_id.clone()).await;

    match result {
        Ok(data) => {
            let all_review_scores: Vec<ProjectReviewScore> = vec![];
            if data.is_empty() {
                return Err((
                    StatusCode::NOT_FOUND,
                    Json(
                        json!({"Description": format!("Got no reviews scores back for the user {}", &user_id)}),
                    ),
                ));
            }
            let (user, _, es) = &data[0];
            let mut performance_data = PerformanceData {
                first_name: user.first_name.clone(),
                last_name: user.last_name.clone(),
                title: user.title.clone(),
                score: es.score,
                replaceability_score: es.replaceability_score,
                review_scores: all_review_scores,
            };

            for (_, review_score, _) in data.iter() {
                performance_data.review_scores.push(review_score.clone());
            }

            let review_summaries = calculate_summary(&performance_data.review_scores);
            let performance_summary = PerformanceSummary {
                user_id: user.id.clone(),
                first_name: performance_data.first_name,
                last_name: performance_data.last_name,
                title: performance_data.title,
                employee_score: performance_data.score,
                replaceability_score: performance_data.replaceability_score,
                review_summaries,
            };
            Ok(Json(json!({"Data": performance_summary})))
        }
        Err(e) => Err((
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(json!({"Description":e.to_string()})),
        )),
    }
}

fn calculate_summary(review_scores: &[ProjectReviewScore]) -> Vec<ProjectSizeReviewSummary> {
    let mut all_weighted_total = 0.0;

    let mut scores_by_size = HashMap::<i32, Vec<ProjectReviewScore>>::new();

    for rs in review_scores.iter() {
        all_weighted_total += rs.score * get_project_size_weight(&rs.project_size);
        if let hash_map::Entry::Vacant(e) = scores_by_size.entry(rs.project_size) {
            e.insert(vec![rs.clone()]);
        } else {
            scores_by_size
                .get_mut(&rs.project_size)
                .unwrap()
                .push(rs.clone())
        }
    }
    let size_review_summaries: Vec<ProjectSizeReviewSummary> = scores_by_size
        .iter()
        .map(|(size, rs)| {
            let mut review_scores = rs.clone();
            review_scores.sort_by(|a, b| b.created_at.cmp(&a.created_at));
            let mut size_total = 0.0;
            let review_summaries: Vec<ReviewSummary> = review_scores
                .iter()
                .map(|review_score| {
                    let weighted_score = review_score.score * get_project_size_weight(size);
                    size_total += weighted_score;
                    ReviewSummary {
                        review_id: review_score.employee_review_id.clone(),
                        employee_score_impact: (weighted_score / all_weighted_total).round_two(),
                        score: (review_score.score).round_two(),
                        submitted_at: review_score.created_at,
                        project_name: review_score.project_name.clone(),
                        project_description: review_score.project_description.clone(),
                    }
                })
                .collect();

            ProjectSizeReviewSummary {
                project_size: *size,
                average_score: (size_total
                    / (review_scores.len() as f64)
                    / get_project_size_weight(size))
                .round_two(),
                employee_score_impact: (size_total / all_weighted_total).round_two(),
                recent_reviews: review_summaries,
            }
        })
        .collect();
    size_review_summaries
}

async fn fetch_direct_report_summary_data(
    conn: &PgPool,
    organization_id: String,
    user_id: String,
) -> Result<Vec<(PerformanceUser, ProjectReviewScore, EmployeeScore)>, sqlx::Error> {
    let query_result = sqlx::query!(
        r#"
        SELECT
            u.id AS user_id, u.first_name, u.last_name, u.email, u.organization_id AS u_organization_id,
            u.role, u.title, u.manager_id as "manager_id?", u.created_at AS u_created_at,
            prs.organization_id AS prs_organization_id, prs.user_id AS prs_user_id, prs.employee_review_id AS prs_employee_review_id,
            prs.manager_review_id AS prs_manager_review_id, prs.score AS prs_score, prs.project_name AS prs_project_name , prs.project_description AS prs_project_description , prs.project_size AS prs_project_size, prs.created_at AS prs_created_at,
            es.organization_id AS es_organization_id, es.employee_id AS es_employee_id, es.score AS es_score,
            es.replaceability_score AS es_replaceability_score, es.updated_at AS es_updated_at, es.created_at AS es_created_at
        FROM 
            users u
            LEFT JOIN project_review_scores prs ON u.id = prs.user_id AND prs.organization_id = u.organization_id
            LEFT JOIN employee_scores es ON u.id = es.employee_id AND es.organization_id = u.organization_id
        WHERE
            u.organization_id = $1
            AND u.manager_id = $2
            AND prs.organization_id IS NOT NULL
        "#
        ,
        organization_id,
        user_id,
    )
    .fetch_all(conn)
    .await?;

    let mut result = Vec::new();
    for record in query_result {
        let user = PerformanceUser {
            id: record.user_id,
            first_name: record.first_name,
            last_name: record.last_name,
            email: record.email,
            organization_id: record.u_organization_id,
            role: record.role,
            title: record.title,
            manager_id: record.manager_id,
            created_at: record.u_created_at,
        };

        let prs = ProjectReviewScore {
            organization_id: record.prs_organization_id,
            user_id: record.prs_user_id,
            employee_review_id: record.prs_employee_review_id,
            manager_review_id: record.prs_manager_review_id,
            score: record.prs_score,
            project_name: record.prs_project_name,
            project_description: record.prs_project_description,
            project_size: record.prs_project_size,
            created_at: record.prs_created_at,
        };

        let es = EmployeeScore {
            organization_id: record.es_organization_id,
            employee_id: record.es_employee_id,
            score: record.es_score,
            replaceability_score: record.es_replaceability_score,
            updated_at: record.es_updated_at,
            created_at: record.es_created_at,
        };

        result.push((user, prs, es));
    }

    Ok(result)
}

pub async fn get_direct_report_summary(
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
    let organization_id = user.organization_id;
    let user_id = user.id;

    let result = fetch_direct_report_summary_data(&conn, organization_id, user_id.clone()).await;

    match result {
        Ok(performance_data) => {
            if performance_data.is_empty() {
                return Err((
                    StatusCode::INTERNAL_SERVER_ERROR,
                    Json(
                        json!({"Description": format!("No data found for the user {}", &user_id)}),
                    ),
                ));
            }
            let mut scores_by_employee = HashMap::<String, PerformanceData>::new();

            // Group together reviews by user.
            for (user, review_scores_opt, employee_score_opt) in performance_data.iter() {
                // If the employee score is none then that means either there are no review scores or
                // the employee score has not been updated yet. Either way we should just skip
                // if employee_score_opt.is_none() {
                //     continue;
                // }

                if scores_by_employee.contains_key(&user.id) {
                    scores_by_employee
                        .get_mut(&user.id)
                        .unwrap()
                        .review_scores
                        .push(review_scores_opt.clone());
                } else {
                    scores_by_employee.insert(
                        user.id.clone(),
                        PerformanceData {
                            first_name: user.first_name.clone(),
                            last_name: user.last_name.clone(),
                            title: user.title.clone(),
                            score: employee_score_opt.score,
                            replaceability_score: employee_score_opt.replaceability_score,
                            review_scores: vec![review_scores_opt.clone()],
                        },
                    );
                }
            }

            let performance_summaries: Vec<PerformanceSummary> = scores_by_employee
                .iter()
                .map(|(user_id, performance_data)| {
                    let review_summaries = calculate_summary(&performance_data.review_scores);
                    PerformanceSummary {
                        user_id: user_id.clone(),
                        first_name: performance_data.first_name.clone(),
                        last_name: performance_data.last_name.clone(),
                        title: performance_data.title.clone(),
                        employee_score: performance_data.score,
                        replaceability_score: performance_data.replaceability_score,
                        review_summaries,
                    }
                })
                .collect();

            Ok(Json(json!({"Description": performance_summaries})))
        }
        Err(e) => Err((
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(
                json!({"Description":format!("Error getting direct report summary: {}",e.to_string())}),
            ),
        )),
    }
}
