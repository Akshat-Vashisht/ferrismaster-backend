use serde::{Deserialize, Serialize};

#[derive(Serialize, Deserialize)]
pub struct OrganizationProject {
    pub id: String,
    pub name: String,
    pub description: String,
    pub size: i32,
    pub organization_id: String,
    pub created_by_id: Option<String>,
    pub created_by_full_name: Option<String>,
    pub goal_id: Option<String>,
    pub goal_name: Option<String>,
}
#[derive(Serialize, Deserialize)]
pub struct OrganizationProjectWithId {
    pub id: String,
    pub name: String,
    pub description: String,
    pub size: i32,
    pub organization_id: String,
    pub created_by_id: String,
    pub goal_id: String,
}

#[derive(Serialize, Deserialize)]
pub struct CreateProjectRequest {
    pub name: String,
    pub description: String,
    pub size: i32,
    pub goal_id: String,
}

pub struct InsertOrganizationProject<'a> {
    pub id: &'a str,
    pub name: &'a str,
    pub description: &'a str,
    pub organization_id: &'a str,
    pub size: &'a i32,
    pub created_by_id: &'a str,
    pub created_by_full_name: &'a str,
    pub goal_id: &'a str,
    pub goal_name: &'a str,
}
