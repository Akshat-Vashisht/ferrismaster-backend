use chrono::NaiveDateTime;
use serde::{Deserialize, Serialize};

#[derive(Serialize, Deserialize)]
pub struct TestModel {
    pub id: String,
    pub organization_id: String,
    pub submitted_by: String,
    pub project_name: String,
    pub project_description: String,
    pub project_size: i32,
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

#[derive(Serialize, Deserialize)]
pub struct ProjectReviewScore {
    pub organization_id: String,
    pub user_id: String,
    pub employee_review_id: String,
    pub manager_review_id: String,
    pub score: f64,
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
    pub project_size: i32,
}

#[derive(Serialize, Deserialize)]
pub struct InsertEmployeeScore {
    pub organization_id: String,
    pub employee_id: String,
    pub score: f64,
    pub replaceability_score: f64,
}
