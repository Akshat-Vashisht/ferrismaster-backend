use chrono::NaiveDateTime;
use serde::{Deserialize, Serialize};

#[derive(Serialize, Deserialize)]
pub struct CreateReviewRequest {
    pub project_id: String,
    pub schema_id: String,
    pub responses: serde_json::Value,
}

#[derive(Serialize, Deserialize, Clone)]
pub struct ProjectReview {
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
}

#[derive(Serialize, Deserialize, Clone)]
pub struct ProjectReviewWithProjectName {
    pub id: Option<String>,
    pub organization_id: Option<String>,
    pub submitted_by: Option<String>,
    pub employee_name: Option<String>,
    pub project_id: Option<String>,
    pub project_name: Option<String>,
    pub project_description: Option<String>,
    pub project_size: Option<i32>,
    pub status: Option<String>,
    pub schema_id: Option<String>,
    pub responses: serde_json::Value,
    pub original_review_id: Option<String>,
    pub created_at: Option<NaiveDateTime>,
    pub submitted_at: Option<NaiveDateTime>,
}

#[derive(Serialize, Deserialize, Clone)]
pub struct ProjectReviewWithProjectNameForAdmin {
    pub id: Option<String>,
    pub organization_id: Option<String>,
    pub submitted_by: Option<String>,
    pub employee_name: Option<String>,
    pub project_id: Option<String>,
    pub project_name: Option<String>,
    pub project_description: Option<String>,
    pub project_size: i32,
    pub status: Option<String>,
    pub schema_id: Option<String>,
    pub responses: serde_json::Value,
    pub counter_responses: serde_json::Value,
    pub original_review_id: Option<String>,
    pub created_at: Option<NaiveDateTime>,
    pub submitted_at: Option<NaiveDateTime>,
}

#[derive(Serialize, Deserialize)]
pub struct GetReviewsResponse {
    pub completed_reviews: Vec<ProjectReviewWithProjectName>,
    pub requested_reviews: Vec<ProjectReviewWithProjectName>,
}

#[derive(Serialize, Deserialize)]
pub struct ManagerResponseModel {
    pub responses: serde_json::Value,
}

pub struct InsertProjectReview<'a> {
    pub id: &'a str,
    pub organization_id: &'a str,
    pub submitted_by: &'a str,
    pub project_id: &'a str,
    pub schema_id: &'a str,
    pub status: &'a str,
    pub responses: &'a serde_json::Value,
    pub original_review_id: Option<&'a str>,
    pub submitted_at: Option<&'a chrono::NaiveDateTime>,
}

#[derive(Serialize, Deserialize)]
pub struct CountReviews {
    pub schema_id: String,
    pub count: Option<i64>,
}