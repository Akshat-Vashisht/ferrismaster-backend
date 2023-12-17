use chrono::NaiveDateTime;
use serde::{Deserialize, Serialize};

#[derive(Serialize, Deserialize)]
pub struct CreateReviewRequestModel {
    pub id: String,
    pub responses: serde_json::Value,
    pub project_id: String,
    pub organization_id: Option<String>,
}

#[derive(Serialize, Deserialize, Clone)]
pub struct ReviewModel {
    pub id: String,
    pub submitted_by: String,
    pub status: String,
    pub responses: serde_json::Value,
    pub original_review_id: Option<String>,
    pub project_id: String,
    pub organization_id: Option<String>,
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
// id VARCHAR(255),
// submittedby VARCHAR(255) NOT NULL,
// status VARCHAR(255) NOT NULL,
// -- schema_id VARCHAR(255) NOT NULL,
// responses json NOT NULL,
// original_review_id VARCHAR(255),
// project_id VARCHAR(255) NOT NULL,
// organization_id VARCHAR(255),
// created_at TIMESTAMP DEFAULT CURRENT_TIMESTAMP NOT NULL,
// submitted_at TIMESTAMP,
// PRIMARY KEY(id)

// id VARCHAR(255),
// organization_id VARCHAR(255),
// submitted_by VARCHAR(255) NOT NULL,
// project_name VARCHAR(255) NOT NULL,
// project_description VARCHAR(1024) NOT NULL,
// project_size INT NOT NULL,
// status VARCHAR(255) NOT NULL,
// schema_id VARCHAR(255) NOT NULL,
// responses json NOT NULL,
// original_review_id VARCHAR(255),
// created_at TIMESTAMP DEFAULT CURRENT_TIMESTAMP NOT NULL,
// submitted_at TIMESTAMP,
// PRIMARY KEY (organization_id, id)
