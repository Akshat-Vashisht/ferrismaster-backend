use chrono::NaiveDateTime;
use derive_more::Display;
use serde::{Deserialize, Serialize};

#[derive(Debug, Deserialize, sqlx::FromRow, Serialize, Clone)]
pub struct User {
    pub id: String,
    pub first_name: String,
    pub last_name: String,
    pub email: String,
    pub password: String, //TODO: remove
    pub organization_id: String,
    pub role: String,
    pub title: Option<String>,
    pub manager_id: Option<String>,
    pub created_at: NaiveDateTime,
}

#[derive(Debug, Deserialize, sqlx::FromRow, Serialize, Clone)]
pub struct JwtUser {
    pub id: String,
    pub first_name: String,
    pub last_name: String,
    pub email: String,
    pub organization_id: String,
    pub roles: Option<Vec<String>>,
    pub title: Option<String>,
    pub manager_id: Option<String>,
    pub created_at: NaiveDateTime,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct TokenClaims {
    pub sub: String,
    pub iat: usize,
    pub exp: usize,
    pub roles: Vec<String>
}

#[derive(Debug, Deserialize)]
pub struct RegisterUserSchema {
    pub first_name: String,
    pub last_name: String,
    pub email: String,
    pub password: String,
    pub organization_id: String,
    pub role: String,
    pub title: Option<String>,
    pub manager_id: Option<String>,
}

#[derive(Debug, Deserialize)]
pub struct LoginUserSchema {
    pub email: String,
    pub password: String,
}

#[derive(Debug, Serialize)]
pub struct FilteredUser {
    pub id: String,
    pub first_name: String,
    pub last_name: String,
    pub email: String,
    pub organization_id: String,
    pub role: String,
    pub title: Option<String>,
    pub manager_id: Option<String>,
    pub created_at: NaiveDateTime,
}

#[derive(Serialize, Debug)]
pub struct UserData {
    pub user: FilteredUser,
}

#[derive(Serialize, Debug)]
pub struct UserResponse {
    pub status: String,
    pub data: UserData,
}

#[derive(Debug, Display, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub enum UserRole {
    #[display(fmt = "Employee")]
    Employee,

    #[display(fmt = "Manager")]
    Manager,

    #[display(fmt = "Admin")]
    Admin,
}

impl From<std::string::String> for UserRole {
    fn from(val: std::string::String) -> Self {
        match val.as_str() {
            "Employee" => UserRole::Employee,
            "Manager" => UserRole::Manager,
            "Admin" => UserRole::Admin,
            // By default he would be given the User(Employee) Role
            _ => UserRole::Employee,
        }
    }
}
