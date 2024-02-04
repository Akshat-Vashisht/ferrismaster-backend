use serde::{Deserialize, Serialize};

#[derive(Serialize, Deserialize)]
pub struct OrganizationProject {
    pub id: String,
    pub name: String,
    pub description: String,
    pub size: i32,
    pub organization_id: String,
}

#[derive(Serialize, Deserialize)]
pub struct CreateProjectRequest {
    pub name: String,
    pub description: String,
    pub size: i32,
}

pub struct InsertOrganizationProject<'a> {
    pub id: &'a str,
    pub name: &'a str,
    pub description: &'a str,
    pub organization_id: &'a str,
    pub size: &'a i32,
}
