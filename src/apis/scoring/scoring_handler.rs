use axum::{extract::State, response::IntoResponse, Json};
use serde_json::json;
use sqlx::PgPool;

use crate::apis::reviews::reviews_handler::fetch_review_by_id;
use crate::apis::scoring::review_scoring::calculate_scores_for_reviews;
use crate::apis::scoring::scoring_model::{
    InsertProjectScoresModel, ProjectScoresModel, TestModel,
};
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
            if r.len() < 1 {
                return Json(
                    json!({"Status":"Failed", "Description": "No completed unscored review found"}),
                );
            };
            Json(json!({"Status":"Success", "Data": r}))
        }
        Err(e) => Json(json!({"Error": e.to_string()})),
    }
}

async fn fetch_unscored_completed_reviews(conn: PgPool) -> Result<Vec<TestModel>, sqlx::Error> {
    let query_result = sqlx::query_as!(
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
    .await;

    query_result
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
                        calculate_scores_for_reviews(&employee_review, &manager_review);
                    let _ = insert_review_score(
                        conn.clone(),
                        InsertProjectScoresModel {
                            employee_review_id: &employee_review.id,
                            manager_review_id: &manager_review.id,
                            score: employee_score,
                            project_size: employee_review.project_size,
                            organization_id: &employee_review.organization_id,
                            user_id: &employee_review.submitted_by,
                        },
                    )
                    .await;

                    let _ = insert_review_score(
                        conn.clone(),
                        InsertProjectScoresModel {
                            employee_review_id: &employee_review.id,
                            manager_review_id: &manager_review.id,
                            score: manager_score,
                            project_size: employee_review.project_size,
                            organization_id: &employee_review.organization_id,
                            user_id: &manager_review.submitted_by,
                        },
                    )
                    .await;
                    scores.push(employee_score);
                    scores.push(manager_score);
                }
            }
            if scores.len() < 1 {
                return Json(
                    json!({"Status": "Failed", "Description":"Scores array returned empty", "Help":"Try checking if there are unscored reviews or not"}),
                );
            }
            Json(json!({"Status": "Success", "Description": scores}))
        }
        Err(e) => Json(json!({"Status": "Failed", "Description": e.to_string()})),
    }
}

async fn insert_review_score(
    conn: PgPool,
    item: InsertProjectScoresModel<'_>,
) -> Result<Vec<ProjectScoresModel>, sqlx::Error> {
    let query_result = sqlx::query_as!(
        ProjectScoresModel,
        "INSERT INTO project_review_scores VALUES ($1, $2, $3, $4, $5, $6) RETURNING *",
        item.organization_id,
        item.user_id,
        item.employee_review_id,
        item.manager_review_id,
        item.score,
        item.project_size,
    )
    .fetch_all(&conn)
    .await;

    query_result
}
