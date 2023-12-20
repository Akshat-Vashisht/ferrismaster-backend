use chrono::NaiveDateTime;
use serde::{Deserialize, Serialize};

#[derive(Serialize, Deserialize)]
pub struct PaybandsModel {
    pub organization_id: String,
    pub title: String,
    pub high: i32,
    pub mid: i32,
    pub low: i32,
    pub created_at: NaiveDateTime,
}
#[derive(Serialize, Deserialize)]
pub struct CreatePaybandsModel {
    pub organization_id: String,
    pub title: String,
    pub high: i32,
    pub mid: i32,
    pub low: i32,
}
