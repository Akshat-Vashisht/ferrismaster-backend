use chrono::NaiveDateTime;
use serde::{Deserialize, Serialize};

#[derive(Serialize, Deserialize)]
pub struct PaybandsModel {
    pub id: String,
    pub organization_id: String,
    pub high: i32,
    pub mid: i32,
    pub low: i32,
    pub position_id: String,
    pub created_at: NaiveDateTime,
}
#[derive(Serialize, Deserialize)]
pub struct CreatePaybandsModel {
    pub id: String,
    pub organization_id: String,
    pub high: i32,
    pub mid: i32,
    pub low: i32,
    pub position_id: String,
}
