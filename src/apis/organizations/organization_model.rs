use chrono::NaiveDateTime;
use serde::{Deserialize, Serialize};

#[derive(Serialize, Deserialize)]
pub struct OrganizationDetails {
    pub id: String,
    pub name: String,
    pub subdomain: String,
    pub user_pool_id: Option<String>,
    pub user_pool_client_id: Option<String>,
    pub created_at: NaiveDateTime,
}

#[derive(Serialize, Deserialize)]
pub struct CreateOrganizationRequest {
    pub name: String,
    pub subdomain: String,
    pub user_pool_id: String,
    pub user_pool_client_id: String,
}
pub struct InsertOrganization<'a> {
    pub id: &'a str,
    pub name: &'a str,
    pub subdomain: &'a str,
    pub user_pool_id: &'a str,
    pub user_pool_client_id: &'a str,
}
