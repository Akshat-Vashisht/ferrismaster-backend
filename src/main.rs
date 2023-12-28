use axum::{response::IntoResponse, routing::get, Json, Router};
use dotenv::dotenv;
use sqlx::PgPool;
use std::env;
use std::net::SocketAddr;

pub mod apis {
    pub mod compensation;
    pub mod organization;
    pub mod organization_goal;
    pub mod paybands;
    pub mod positions;
    pub mod projects;
    pub mod reviews;
    pub mod roles;
    pub mod scoring;
    pub mod user;
}
mod errors;
mod routes;
use tower_http::cors::CorsLayer;
mod jwt_auth;

use axum::http::{
    header::{ACCEPT, AUTHORIZATION, CONTENT_TYPE},
    HeaderValue, Method,
};

async fn health_checker_handler() -> impl IntoResponse {
    const MESSAGE: &str = "Production Code !!!";
    let json_response = serde_json::json!({
        "Status": "Success",
        "Description": MESSAGE
    });
    Json(json_response)
}

#[derive(Clone, Debug)]
pub struct AppState {
    pub db_pool: PgPool,
}

#[tokio::main]
async fn main() {
    dotenv().ok();
    let url = env::var("DATABASE_URL").unwrap();
    let pool = PgPool::connect(&url).await.unwrap();
    let state = AppState { db_pool: pool };

    let cors = CorsLayer::new()
        .allow_origin("http://localhost:3000".parse::<HeaderValue>().unwrap())
        .allow_methods([Method::GET, Method::POST, Method::PATCH, Method::DELETE])
        .allow_credentials(true)
        .allow_headers([AUTHORIZATION, ACCEPT, CONTENT_TYPE]);

    let app = Router::new()
        .route("/apis/healthchecker", get(health_checker_handler))
        .merge(routes::configure(state))
        .layer(cors);

    let address = SocketAddr::from(([127, 0, 0, 1], 8000));
    println!("Listening on {}", address);
    axum::Server::bind(&address)
        .serve(app.into_make_service())
        .await
        .unwrap();
}
