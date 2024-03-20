use chrono::NaiveDateTime;
use serde::{Deserialize, Serialize};

#[derive(Serialize, Deserialize)]
pub struct OrganizationGoal {
    pub id: String,
    pub name: String,
    pub description: String,
    pub status: i32,
    pub organization_id: String,
    pub created_at: NaiveDateTime,
}

#[derive(Serialize, Deserialize)]
pub struct CreateGoalRequest {
    pub name: String,
    pub description: String,
}
pub struct InsertOrganizationGoal<'a> {
    pub id: &'a str,
    pub organization_id: &'a str,
    pub name: &'a str,
    pub description: &'a str,
    pub status: &'a i32,
}

#[derive(Serialize, Deserialize)]
pub struct UpdateGoalRequest {
    pub name: Option<String>,
    pub description: Option<String>,
}
