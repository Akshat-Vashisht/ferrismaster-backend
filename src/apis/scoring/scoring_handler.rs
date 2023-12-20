use axum::{extract::State, response::IntoResponse, Json};
use serde_json::json;
use sqlx::{postgres::PgRow, PgPool};

use crate::apis::scoring::scoring_model::TestModel;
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
        Ok(r) => Json(json!({"Success": r})),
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
    let res = fetch_unscored_completed_reviews(conn).await;

    let mut scores: Vec<f64> = vec![];
    for manager_review in res.iter() {}
    // Need to seperate the logic for fetch_review_by_id in review module
    todo!()
}
