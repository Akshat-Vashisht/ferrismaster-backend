use argon2::{password_hash::SaltString, Argon2, PasswordHash, PasswordHasher, PasswordVerifier};
use axum::{
    extract::{Multipart, Path, State},
    http::{header, Response, StatusCode},
    response::IntoResponse,
    Extension, Json,
};
use axum_extra::extract::cookie::{Cookie, SameSite};
use csv::Reader;
use futures::future::join_all;
use jsonwebtoken::{encode, EncodingKey, Header};
use rand_core::OsRng;
use serde::{Deserialize, Serialize};
use serde_json::json;
use sqlx::types::JsonValue;
use sqlx::PgPool;
use tokio::task;
use uuid::Uuid;

use crate::apis::user::{
    email_auth::verify_token,
    user_model::{
        FilteredUser, LoginUserSchema, RegisterUserSchema, TokenClaims, UploadUserSchema, User,
        UserRole,
    },
};
use crate::AppState;

use dotenv::dotenv;
use std::{
    env,
    sync::{Arc, Mutex},
};

use super::email_auth::send_password_reset_email;

pub async fn register_user_handler(
    State(state): State<AppState>,
    Json(body): Json<RegisterUserSchema>,
) -> impl IntoResponse {
    let conn = state.db_pool;

    let user_exists: Option<bool> =
        sqlx::query_scalar("SELECT EXISTS(SELECT 1 FROM users WHERE email = $1)")
            .bind(body.email.to_owned().to_ascii_lowercase())
            .fetch_one(&conn)
            .await
            .map_err(|e| {
                (
                    StatusCode::INTERNAL_SERVER_ERROR,
                    Json(json!({"Description": e.to_string()})),
                )
            })?;

    if let Some(exists) = user_exists {
        if exists {
            return Err((
                StatusCode::CONFLICT,
                Json(json!({"Description": "User with that email already exists"})),
            ));
        }
    }

    let salt = SaltString::generate(&mut OsRng);
    let hashed_password = Argon2::default()
        .hash_password(body.password.as_bytes(), &salt)
        .map_err(|e| {
            (
                StatusCode::INTERNAL_SERVER_ERROR,
                Json(json!({ "Description": format!("Error while hashing password: {}", e)})),
            )
        })
        .map(|hash| hash.to_string())?;

    let user_role: UserRole = body.role.into();
    let uuid = uuid::Uuid::new_v4().to_string();
    let user = sqlx::query_as!(
        User,
        "INSERT INTO users (id, first_name, last_name, email, password, role, title, manager_id, organization_id) VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9) RETURNING *",
        uuid,
        body.first_name,
        body.last_name,
        body.email.to_ascii_lowercase(),
        hashed_password,
        user_role.to_string(),
        body.title,
        body.manager_id,
        body.organization_id
    )
    .fetch_one(&conn)
    .await
    .map_err(|e| {
        (StatusCode::INTERNAL_SERVER_ERROR, Json(json!({"Description": e.to_string()})))
    })?;

    Ok(Json(json!({
        "Data": filter_user_record(&user)
    })))
}

pub async fn login_user_handler(
    State(state): State<AppState>,
    Json(body): Json<LoginUserSchema>,
) -> impl IntoResponse {
    let conn = state.db_pool;
    let user = sqlx::query_as!(
        User,
        "SELECT * FROM users WHERE email = $1",
        body.email.to_ascii_lowercase()
    )
    .fetch_optional(&conn)
    .await
    .map_err(|e| {
        (
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(json!({"Description": e.to_string()})),
        )
    })?
    .ok_or_else(|| {
        (
            StatusCode::BAD_REQUEST,
            Json(json!({"Description": "Invalid email or password",})),
        )
    })?;

    let is_valid = match PasswordHash::new(&user.password) {
        Ok(parsed_hash) => Argon2::default()
            .verify_password(body.password.as_bytes(), &parsed_hash)
            .map_or(false, |_| true),
        Err(_) => false,
    };

    if !is_valid {
        return Err((
            StatusCode::BAD_REQUEST,
            Json(json!({"Description": "Invalid email or password"})),
        ));
    }

    let now = chrono::Utc::now();
    let iat = now.timestamp() as usize;

    // CHANGE EXPIRY HERE ACCORDING TO USE
    let exp = (now + chrono::Duration::minutes(60)).timestamp() as usize;
    let claims: TokenClaims = TokenClaims {
        sub: user.id.to_string(),
        exp,
        iat,
    };
    dotenv().ok();
    let key = env!("JWT_TOKEN");
    let token = encode(
        &Header::default(),
        &claims,
        &EncodingKey::from_secret(key.as_ref()),
    )
    .unwrap();

    let cookie = Cookie::build(("token", token.to_owned()))
        .path("/")
        .max_age(time::Duration::hours(1))
        .same_site(SameSite::Lax)
        .http_only(true);

    let mut response = Response::new(json!({"Token": token}).to_string());
    response
        .headers_mut()
        .insert(header::SET_COOKIE, cookie.to_string().parse().unwrap());
    Ok(response)
}

pub async fn logout_handler() -> impl IntoResponse {
    let cookie = Cookie::build(("token", ""))
        .path("/")
        .max_age(time::Duration::hours(-1))
        .same_site(SameSite::Lax)
        .http_only(true);

    let mut response = Response::new(json!({"Description": "Logged out"}).to_string());
    response
        .headers_mut()
        .insert(header::SET_COOKIE, cookie.to_string().parse().unwrap());
    response
}

fn filter_user_record(user: &User) -> FilteredUser {
    FilteredUser {
        id: user.id.to_owned(),
        email: user.email.to_owned(),
        first_name: user.first_name.to_owned(),
        last_name: user.last_name.to_owned(),
        organization_id: user.organization_id.to_owned(),
        role: user.role.to_owned(),
        title: user.title.to_owned(),
        manager_id: user.manager_id.to_owned(),
        created_at: user.created_at.to_owned(),
    }
}

pub async fn fetch_user_by_id(
    conn: &PgPool,
    organization_id: &str,
    user_id: &str,
) -> Result<User, sqlx::Error> {
    sqlx::query_as!(
        User,
        "SELECT * FROM users WHERE id = $1 AND organization_id = $2",
        user_id,
        organization_id
    )
    .fetch_one(conn)
    .await
}

pub async fn get_user_by_id(
    State(state): State<AppState>,
    Extension(user): Extension<User>,
    Path(user_id): Path<String>,
) -> impl IntoResponse {
    let conn = state.db_pool;
    let organization_id = user.organization_id.as_ref();
    let query_result = fetch_user_by_id(&conn, organization_id, &user_id).await;

    match query_result {
        Ok(users) => Ok(Json(json!({"Data":users}))),
        Err(e) => Err((
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(json!({"Description":e.to_string()})),
        )),
    }
}

pub async fn fetch_user_info(Extension(user): Extension<User>) -> impl IntoResponse {
    Json(json!({"user_data":filter_user_record(&user)}))
}

pub async fn get_all_users(
    State(state): State<AppState>,
    Extension(user): Extension<User>,
) -> impl IntoResponse {
    let conn = state.db_pool;
    let user_role: UserRole = user.role.into();
    if user_role != UserRole::Admin {
        return Err((
            StatusCode::UNAUTHORIZED,
            Json(json!({"Description":"Only admin can access"})),
        ));
    }
    let organization_id = &user.organization_id;
    let query_result = fetch_all_users(&conn, organization_id).await;
    match query_result {
        Ok(users) => {
            let data: Vec<FilteredUser> = users.iter().map(filter_user_record).collect();
            Ok(Json(json!({"Data":data})))
        }
        Err(e) => Err((
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(json!({"Description":e.to_string()})),
        )),
    }
}

pub async fn fetch_all_users(
    conn: &PgPool,
    organization_id: &str,
) -> Result<Vec<User>, sqlx::Error> {
    sqlx::query_as!(
        User,
        "SELECT * FROM users WHERE organization_id = $1",
        organization_id
    )
    .fetch_all(conn)
    .await
}

#[derive(Serialize)]
struct BadEntry {
    email: String,
    title: String,
    description: String,
}

pub async fn upload_users_handler(
    State(state): State<AppState>,
    Extension(user): Extension<User>,
    mut file: Multipart,
) -> impl IntoResponse {
    let user_role: UserRole = user.role.into();
    if user_role != UserRole::Admin {
        return Err((
            StatusCode::UNAUTHORIZED,
            Json(json!({"Description":"Only admin can access"})),
        ));
    }
    let conn = state.db_pool;
    let mut users: Vec<User> = vec![];
    let mut bad_entries: Vec<BadEntry> = vec![];
    while let Some(field) = file.next_field().await.unwrap() {
        let data = field.bytes().await.unwrap();

        let body = String::from_utf8(data.to_vec()).unwrap();
        let mut rdr = Reader::from_reader(body.as_bytes());
        for result in rdr.deserialize() {
            let record: UploadUserSchema = result.unwrap();

            let user_exists: Option<bool> =
                sqlx::query_scalar("SELECT EXISTS(SELECT 1 FROM users WHERE email = $1)")
                    .bind(record.email.to_owned().to_ascii_lowercase())
                    .fetch_one(&conn)
                    .await
                    .map_err(|e| {
                        bad_entries.push(BadEntry {
                            email: record.email.clone(),
                            title: "Internal Server Error".to_string(),
                            description: e.to_string(),
                        });
                    })
                    .unwrap();

            if let Some(exists) = user_exists {
                if exists {
                    bad_entries.push(BadEntry {
                        email: record.email.clone(),
                        title: "User already exists".to_string(),
                        description: "User already exists".to_string(),
                    });
                    continue;
                }
            }

            let password = Uuid::new_v4();
            let salt = SaltString::generate(&mut OsRng);
            let hashed_password = match Argon2::default().hash_password(password.as_bytes(), &salt)
            {
                Ok(hash) => hash.to_string(),
                Err(e) => {
                    bad_entries.push(BadEntry {
                        email: record.email.clone(),
                        title: "Error while creating password".to_string(),
                        description: e.to_string(),
                    });
                    continue;
                }
            };
            let uuid = uuid::Uuid::new_v4().to_string();
            let user = match sqlx::query_as!(
                User,
                "
                WITH mg_id AS (
                    SELECT id FROM users WHERE email = $1
                )
                INSERT INTO users (id, first_name, last_name, email, password, role, title, manager_id, organization_id)
                SELECT $2, $3, $4, $5, $6, $7, $8, id, $9 FROM mg_id
                RETURNING *
                ",
                record.manager_email,
                uuid,
                record.first_name,
                record.last_name,
                record.email.to_ascii_lowercase(),
                hashed_password,
                "Employee",
                record.title,
                user.organization_id
            )
            .fetch_one(&conn)
            .await
            {
                Ok(user) => user,
                Err(e) => {
                    if e.to_string().contains("no rows returned by a query that expected to return at least one row"){
                        bad_entries.push(BadEntry {
                            email: record.email,
                            title: "Manager not found".to_string(),
                            description: "No manager found for the manager email provided for this user".to_string(),
                        });
                    } else {
                        bad_entries.push(BadEntry {
                            email: record.email,
                            title: "Error while inserting user".to_string(),
                            description: e.to_string(),
                        });
                    }
                    continue;
                }
            };
            users.push(user);
        }
    }
    let data: Vec<FilteredUser> = users.iter().map(filter_user_record).collect();

    Ok(Json(json!({"Data":data, "failed_data": bad_entries})))
}

pub async fn upload_managers_handler(
    State(state): State<AppState>,
    Extension(user): Extension<User>,
    mut file: Multipart,
) -> impl IntoResponse {
    let user_role: UserRole = user.role.into();
    if user_role != UserRole::Admin {
        return Err((
            StatusCode::UNAUTHORIZED,
            Json(json!({"Description":"Only admin can access"})),
        ));
    }
    let conn = state.db_pool;
    let mut users: Vec<User> = vec![];
    let mut bad_entries: Vec<BadEntry> = vec![];
    while let Some(field) = file.next_field().await.unwrap() {
        let data = field.bytes().await.unwrap();

        let body = String::from_utf8(data.to_vec()).unwrap();
        let mut rdr = Reader::from_reader(body.as_bytes());
        for result in rdr.deserialize() {
            let record: UploadUserSchema = result.unwrap();

            let user_exists: Option<bool> =
                sqlx::query_scalar("SELECT EXISTS(SELECT 1 FROM users WHERE email = $1)")
                    .bind(record.email.to_owned().to_ascii_lowercase())
                    .fetch_one(&conn)
                    .await
                    .map_err(|e| {
                        bad_entries.push(BadEntry {
                            email: record.email.clone(),
                            title: "Internal Server Error".to_string(),
                            description: e.to_string(),
                        });
                    })
                    .unwrap();

            if let Some(exists) = user_exists {
                if exists {
                    bad_entries.push(BadEntry {
                        email: record.email.clone(),
                        title: "User already exists".to_string(),
                        description: "User already exists".to_string(),
                    });
                    continue;
                }
            }

            let password = Uuid::new_v4();
            let salt = SaltString::generate(&mut OsRng);
            let hashed_password = match Argon2::default().hash_password(password.as_bytes(), &salt)
            {
                Ok(hash) => hash.to_string(),
                Err(e) => {
                    bad_entries.push(BadEntry {
                        email: record.email.clone(),
                        title: "Error while creating password".to_string(),
                        description: e.to_string(),
                    });
                    continue;
                }
            };
            let uuid = uuid::Uuid::new_v4().to_string();
            let user = match sqlx::query_as!(
                User,
                "
                INSERT INTO users (id, first_name, last_name, email, password, role, title, organization_id) VALUES
                ($1, $2, $3, $4, $5, $6, $7, $8)
                RETURNING *
                ",
                uuid,
                record.first_name,
                record.last_name,
                record.email.to_ascii_lowercase(),
                hashed_password,
                "Manager",
                record.title,
                user.organization_id
            )
            .fetch_one(&conn)
            .await
            {
                Ok(user) => user,
                Err(e) => {
                    bad_entries.push(BadEntry {
                        email: record.email,
                        title: "Error while inserting user".to_string(),
                        description: e.to_string(),
                    });
                    continue;
                }
            };
            users.push(user);
        }
    }
    let data: Vec<FilteredUser> = users.iter().map(filter_user_record).collect();

    Ok(Json(json!({"Data":data, "failed_data": bad_entries})))
}

pub async fn get_user_by_email(
    State(state): State<AppState>,
    Extension(user): Extension<User>,
    Path(email): Path<String>,
) -> impl IntoResponse {
    let conn = state.db_pool;
    let organization_id = user.organization_id;
    let query_result = sqlx::query_as!(
        User,
        "SELECT * FROM users WHERE email = $1 AND organization_id = $2",
        email,
        organization_id
    )
    .fetch_one(&conn)
    .await;

    match query_result {
        Ok(users) => Ok(Json(json!({"Data":users}))),
        Err(e) => Err((
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(json!({"Description":e.to_string()})),
        )),
    }
}

#[derive(Debug, Serialize, Deserialize)]
pub struct ResetEmailSchema {
    emails: Vec<String>,
}
use crate::apis::user::email_auth::create_smtp_pool;

pub async fn forgot_password(
    Json(body): Json<ResetEmailSchema>,
) -> Result<Json<JsonValue>, StatusCode> {
    let emails = body.emails;

    let data = Arc::new(Mutex::new(vec![]));
    let bad_entries = Arc::new(Mutex::new(vec![]));

    let smtp_pool = create_smtp_pool();

    let tasks = emails
        .into_iter()
        .map(|email| {
            let data = Arc::clone(&data);
            let bad_entries = Arc::clone(&bad_entries);
            let smtp_pool = smtp_pool.clone();

            task::spawn(async move {
                match send_password_reset_email(&smtp_pool, &email).await {
                    Ok(_) => {
                        let mut data_lock = data.lock().unwrap();
                        data_lock.push(email);
                    }
                    Err(e) => {
                        let mut bad_entries_lock = bad_entries.lock().unwrap();
                        bad_entries_lock.push(BadEntry {
                            email,
                            title: "Email not sent".to_string(),
                            description: e.to_string(),
                        });
                    }
                }
            })
        })
        .collect::<Vec<_>>();

    join_all(tasks).await;

    Ok(Json(json!({
        "Data": *data.lock().unwrap(),
        "failed_data": *bad_entries.lock().unwrap(),
    })))
}

#[derive(Deserialize)]
pub struct ResetPassword {
    token: String,
    password: String,
}

pub async fn reset_password(
    State(state): State<AppState>,
    Json(body): Json<ResetPassword>,
) -> impl IntoResponse {
    let token = body.token;
    let password = body.password;
    let conn = state.db_pool;
    let email = verify_token(token.as_str())
        .map_err(|e| {
            (
                StatusCode::INTERNAL_SERVER_ERROR,
                Json(json!({ "Description": format!("Error while verifying token: {}", e.to_string())})),
            )
        })
        .map(|email: String| email.to_string())?;

    let salt = SaltString::generate(&mut OsRng);
    let hashed_password = Argon2::default()
        .hash_password(password.as_bytes(), &salt)
        .map_err(|e| {
            (
                StatusCode::INTERNAL_SERVER_ERROR,
                Json(json!({ "Description": format!("Error while hashing password: {}", e)})),
            )
        })
        .map(|hash| hash.to_string())?;

    let query_result = sqlx::query_as!(
        User,
        "UPDATE users SET PASSWORD = $1 WHERE email = $2 RETURNING *",
        hashed_password,
        email,
    )
    .fetch_all(&conn)
    .await;

    match query_result {
        Ok(user) => {
            if user.is_empty() {
                return Err((
                    StatusCode::INTERNAL_SERVER_ERROR,
                    Json(json!({"Description": "No User Found with that email"})),
                ));
            }
            Ok(Json(json!({"Description":user[0]})))
        }
        Err(e) => Err((
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(json!({"Description": e.to_string()})),
        )),
    }
}
