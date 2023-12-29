use chrono::NaiveDateTime;
use serde::{Deserialize, Serialize};

#[derive(Serialize, Deserialize)]
pub struct OrganizationGoalModel {
    pub id: String,
    pub name: String,
    pub description: String,
    pub status: i32,
    pub organization_id: String,
    pub created_at: NaiveDateTime,
}

#[derive(Serialize, Deserialize)]
pub struct CreateOrganizationGoalModel {
    pub id: String,
    pub name: String,
    pub description: String,
    pub status: i32,
    pub organization_id: String,
}
