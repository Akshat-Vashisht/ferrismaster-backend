use axum::{
    extract::State,
    http::{header, Request, StatusCode},
    middleware::Next,
    response::IntoResponse,
    Json,
};

use axum_extra::extract::cookie::CookieJar;
use jsonwebtoken::{decode, DecodingKey, Validation};
use serde::Serialize;

use crate::apis::user::user_model::{TokenClaims, User};
use crate::AppState;

use dotenv::dotenv;
use std::env;

#[derive(Debug, Serialize)]
pub struct ErrorResponse {
    pub status: &'static str,
    pub description: String,
}

pub async fn auth<B>(
    State(state): State<AppState>,
    cookie_jar: CookieJar,
    mut req: Request<B>,
    next: Next<B>,
) -> Result<impl IntoResponse, (StatusCode, Json<ErrorResponse>)> {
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

                    // if auth_value.starts_with("Bearer ") {
                    //     Some(auth_value[7..].to_owned())
                    // } else {
                    //     None
                    // }
                })
        });

    let token = token.ok_or_else(|| {
        let json_error = ErrorResponse {
            status: "Failed",
            description: "You are not logged in".to_string(),
        };
        (StatusCode::UNAUTHORIZED, Json(json_error))
    })?;

    dotenv().ok();
    let key = env!("JWT_TOKEN");

    let claims = decode::<TokenClaims>(
        &token,
        &DecodingKey::from_secret(key.as_ref()),
        &Validation::default(),
    )
    .map_err(|_| {
        let json_error = ErrorResponse {
            status: "Failed",
            description: "Invalid token".to_string(),
        };
        (StatusCode::UNAUTHORIZED, Json(json_error))
    })?
    .claims;

    // UNCOMMENT IF YOU WANT TO USE UUID
    // let user_id = uuid::Uuid::parse_str(&claims.sub).map_err(|_| {
    //     let json_error = ErrorResponse {
    //         status: "Failed",
    //         description: "Invalid token".to_string(),
    //     };
    //     (StatusCode::UNAUTHORIZED, Json(json_error))
    // })?;

    // Otherwise use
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
        let json_error = ErrorResponse {
            status: "Failed",
            description: format!("Error fetching user from database: {}", e),
        };
        (StatusCode::INTERNAL_SERVER_ERROR, Json(json_error))
    })?;

    let user = user.ok_or_else(|| {
        let json_error = ErrorResponse {
            status: "Failed",
            description: "The user belonging to this token no longer exists".to_string(),
        };
        (StatusCode::UNAUTHORIZED, Json(json_error))
    })?;
    req.extensions_mut().insert(user);
    Ok(next.run(req).await)
}
