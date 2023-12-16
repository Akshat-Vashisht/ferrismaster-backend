use chrono::NaiveDateTime;
use serde::{Deserialize, Serialize};

#[derive(Serialize, Deserialize)]
pub struct OrganizationDetailsModel {
    pub id: String,
    pub name: String,
    pub subdomain: String,
    pub user_pool_id: Option<String>,
    pub user_pool_client_id: Option<String>,
    pub created_at: NaiveDateTime,
}

#[derive(Serialize, Deserialize)]
pub struct CreateOrganizationDetailsModel {
    pub id: String,
    pub name: String,
    pub subdomain: String,
    pub user_pool_id: String,
    pub user_pool_client_id: String,
}
