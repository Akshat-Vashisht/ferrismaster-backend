use crate::jwt_auth::auth;
use crate::{apis::user::user_handler, AppState};
use axum::{
    middleware,
    routing::{get, post},
    Router,
};

pub fn user_routes(state: &AppState) -> Router {
    Router::new()
        .route("/register", post(user_handler::register_user_handler))
        .route("/login", post(user_handler::login_user_handler))
        .route(
            "/logout",
            get(user_handler::logout_handler)
                .route_layer(middleware::from_fn_with_state(state.clone(), auth)),
        )
        .route(
            "/me",
            get(user_handler::fetch_user_info)
                .route_layer(middleware::from_fn_with_state(state.clone(), auth)),
        )
        // .route(
        //     "/fetchUserById/:id",
        //     get(user_handler::get_user_by_id)
        //         .route_layer(middleware::from_fn_with_state(state.clone(), auth)),
        // )
        .route(
            "/fetch-users",
            get(user_handler::get_all_users)
                .route_layer(middleware::from_fn_with_state(state.clone(), auth)),
        )
        .route(
            "/upload-users",
            post(user_handler::upload_users_handler)
                .route_layer(middleware::from_fn_with_state(state.clone(), auth)),
        )
        .route(
            "/upload-managers",
            post(user_handler::upload_managers_handler)
                .route_layer(middleware::from_fn_with_state(state.clone(), auth)),
        )
        .route(
            "/forgot-password",
            post(user_handler::forgot_password)
                .route_layer(middleware::from_fn_with_state(state.clone(), auth)),
        )
        .route("/reset-password", post(user_handler::reset_password))
        .with_state(state.clone())
}
