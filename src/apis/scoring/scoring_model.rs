use chrono::NaiveDateTime;
use serde::{Deserialize, Serialize};

#[derive(Serialize, Deserialize)]
pub struct TestModel {
    pub id: String,
    pub organization_id: String,
    pub submitted_by: String,
    pub employee_name: String,
    pub project_id: String,
    pub status: String,
    pub schema_id: String,
    pub responses: serde_json::Value,
    pub original_review_id: Option<String>,
    pub created_at: NaiveDateTime,
    pub submitted_at: Option<NaiveDateTime>,
    pub user_id: Option<String>,
    pub employee_review_id: Option<String>,
    pub manager_review_id: Option<String>,
    pub score: Option<f64>,
}

#[derive(Serialize, Deserialize, Clone)]
pub struct ProjectReviewScoreWithId {
    pub organization_id: String,
    pub user_id: String,
    pub employee_review_id: String,
    pub manager_review_id: String,
    pub score: f64,
    pub project_id: String,
    pub created_at: NaiveDateTime,
}

#[derive(Serialize, Deserialize, Clone)]
pub struct ProjectReviewScore {
    pub organization_id: String,
    pub user_id: String,
    pub employee_review_id: String,
    pub manager_review_id: String,
    pub score: f64,
    pub project_name: String,
    pub project_description: String,
    pub project_size: i32,
    pub created_at: NaiveDateTime,
}

#[derive(Serialize, Deserialize)]
pub struct InsertProjectReviewScore<'a> {
    pub organization_id: &'a str,
    pub user_id: &'a str,
    pub employee_review_id: &'a str,
    pub manager_review_id: &'a str,
    pub score: f64,
    pub project_id: &'a str,
}

#[derive(Serialize, Deserialize)]
pub struct InsertEmployeeScore {
    pub organization_id: String,
    pub employee_id: String,
    pub score: f64,
    pub replaceability_score: f64,
}

#[derive(Serialize, Deserialize)]
pub struct EmployeeScore {
    pub organization_id: String,
    pub employee_id: String,
    pub score: f64,
    pub replaceability_score: Option<f64>,
    pub updated_at: chrono::NaiveDateTime,
    pub created_at: chrono::NaiveDateTime,
}

#[derive(Debug, Deserialize)]
pub struct PerformanceUser {
    pub id: String,
    pub first_name: String,
    pub last_name: String,
    pub email: String,
    pub organization_id: String,
    pub role: String,
    pub title: Option<String>,
    pub manager_id: Option<String>,
    pub created_at: NaiveDateTime,
}

#[derive(Serialize, Deserialize)]
pub struct ReviewSummary {
    pub review_id: String,
    pub employee_score_impact: f64,
    pub project_name: String,
    pub project_description: String,
    pub score: f64,
    pub submitted_at: chrono::NaiveDateTime,
}

#[derive(Serialize, Deserialize)]
pub struct ProjectSizeReviewSummary {
    pub project_size: i32,
    pub average_score: f64,
    pub employee_score_impact: f64,
    pub recent_reviews: Vec<ReviewSummary>,
}

#[derive(Serialize, Deserialize)]
pub struct PerformanceSummary {
    pub user_id: String,
    pub first_name: String,
    pub last_name: String,
    pub title: Option<String>,
    pub employee_score: f64,
    pub replaceability_score: Option<f64>,
    pub review_summaries: Vec<ProjectSizeReviewSummary>,
}
