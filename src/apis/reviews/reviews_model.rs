use chrono::NaiveDateTime;
use serde::{Deserialize, Serialize};

#[derive(Serialize, Deserialize)]
pub struct CreateReviewRequestModel {
    pub id: String,
    pub project_name: String,
    pub project_description: String,
    pub project_size: i32,
    pub schema_id: String,
    pub responses: serde_json::Value,
}

#[derive(Serialize, Deserialize, Clone)]
pub struct ReviewModel {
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
}

#[derive(Serialize, Deserialize)]
pub struct GetReviewsResponse {
    pub completed_reviews: Vec<ReviewModel>,
    pub requested_reviews: Vec<ReviewModel>,
}

#[derive(Serialize, Deserialize)]
pub struct ManagerResponseModel {
    pub responses: serde_json::Value,
}
