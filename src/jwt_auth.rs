use axum::{
    body::Body,
    extract::State,
    http::{header, Request, StatusCode},
    middleware::Next,
    response::IntoResponse,
    Json,
};

use axum_extra::extract::cookie::CookieJar;
use jsonwebtoken::{decode, DecodingKey, Validation};
use serde_json::json;

use crate::apis::user::user_model::{TokenClaims, User};
use crate::AppState;

use dotenv::dotenv;
use std::env;

pub async fn auth(
    State(state): State<AppState>,
    cookie_jar: CookieJar,
    mut req: Request<Body>,
    next: Next,
) -> Result<impl IntoResponse, (StatusCode, Json<serde_json::Value>)> {
    let token = cookie_jar
        .get("token")
        .map(|cookie| cookie.value().to_string())
        .or_else(|| {
            req.headers()
                .get(header::AUTHORIZATION)
                .and_then(|auth_header| auth_header.to_str().ok())
                .and_then(|auth_value| {
                    auth_value
                        .strip_prefix("Bearer ")
                        .map(|auth_value| auth_value.to_owned())
                })
        });

    let token = token.ok_or_else(|| {
        (
            StatusCode::UNAUTHORIZED,
            Json(json!({"Description": "You are not logged in"})),
        )
    })?;

    dotenv().ok();
    let key = env!("JWT_TOKEN");

    let claims = decode::<TokenClaims>(
        &token,
        &DecodingKey::from_secret(key.as_ref()),
        &Validation::default(),
    )
    .map_err(|_| {
        (
            StatusCode::UNAUTHORIZED,
            Json(json!({"Description":"Invalid token"})),
        )
    })?
    .claims;
    let user_id = claims.sub;

    let conn = state.db_pool;
    let user = sqlx::query_as!(
        User,
        "SELECT * FROM users WHERE id = $1",
        user_id.to_string(),
    )
    .fetch_optional(&conn)
    .await
    .map_err(|e| {
        (
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(json!({"Description":format!("Error fetching user from database: {}", e)})),
        )
    })?;

    let user = user.ok_or_else(|| {
        (
            StatusCode::UNAUTHORIZED,
            Json(json!({"Description":"The user belonging to this token no longer exists"})),
        )
    })?;
    req.extensions_mut().insert(user);
    Ok(next.run(req).await)
}
