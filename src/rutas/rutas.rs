use crate::db_conexion::pool_state::AppState;
use crate::handler::delete::update_user_status_by_id_handler;
use crate::handler::{
    find_by_id_handler, find_user_by_email, getall, loggin_handler, register_user,
    update_user_password_handler,
};
// use crate::jwt::jwt::JwtService;
use crate::middleware::auth_middleware::auth_middleware;

use axum::middleware;
use axum::{
    routing::{get, patch, post, put},
    Router,
};

pub fn login_routes(state: AppState) -> Router {
    Router::new()
        .route("/register-email", post(register_user))
        .route("/login", post(loggin_handler))
        .with_state(state)
}

pub fn routes_protected(state: AppState) -> Router {
    Router::new()
        .route("/", get(getall))
        .route("/find-by-email", get(find_user_by_email))
        .route("/find-by-id/{id}", get(find_by_id_handler))
        .route(
            "/email/{id}/status",
            patch(update_user_status_by_id_handler),
        )
        .route("/update-password/{id}", put(update_user_password_handler))
        .route_layer(middleware::from_fn_with_state(
            state.clone(),
            auth_middleware,
        ))
        .with_state(state)
}

pub fn routes(state: AppState) -> Router {
    Router::new()
        .merge(login_routes(state.clone()))
        .merge(routes_protected(state.clone()))
}
