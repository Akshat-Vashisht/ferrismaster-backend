use serde::{Deserialize, Serialize};

#[derive(Serialize, Deserialize, Debug)]
pub struct Compensation {
    pub user_id: String,
    pub organization_id: String,
    pub base_pay: i32,
    pub variable_pay: Option<i32>,
    pub target_commissions: Option<i32>,
    pub created_at: chrono::NaiveDateTime,
    pub updated_at: chrono::NaiveDateTime,
}

#[derive(Serialize, Deserialize, Clone, Debug)]
pub struct Payband {
    pub organization_id: String,
    pub title: String,
    pub high: i32,
    pub mid: i32,
    pub low: i32,
    pub created_at: chrono::NaiveDateTime,
}

#[derive(Serialize, Deserialize)]
pub struct CompensationResponse {
    pub user_id: String,
    pub organization_id: String,
    pub base_pay: f64,
    pub variable_pay: Option<f64>,
    pub target_commissions: Option<f64>,
    pub payband: Option<Payband>,
    pub percentile: Option<f64>,
    pub created_at: chrono::NaiveDateTime,
    pub updated_at: chrono::NaiveDateTime,
}

#[derive(Serialize, Deserialize)]
pub struct BudgetData {
    pub role: String,
    pub title: Option<String>,
    pub email: String,
    pub first_name: String,
    pub last_name: String,
    pub manager_name: Option<String>,
    pub base_pay: Option<f64>,
    pub score: f64,
    pub replaceability_score: Option<f64>,
    pub target_commissions: Option<f64>,
    pub variable_pay: Option<f64>,
}
