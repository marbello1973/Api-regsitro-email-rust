use crate::db_conexion::pool_state::AppState;
use crate::entidades::register::{Register, RegisterUser};
use crate::errors::RegisterError;
// use crate::jwt::jwt::JwtSersice;
use crate::services::{loggin_service, register_service};
use axum::{extract::State, Json};
use serde::{Deserialize, Serialize};

#[derive(Debug, serde::Deserialize)]
pub struct LoginRequest {
    pub email: String,
    pub password_hash: String,
}

#[derive(Debug, Deserialize, Serialize)]
pub struct LoginResponse {
    pub token: String,
    pub user_id: String,
    pub email: String,
}

pub async fn loggin_handler(
    State(state): State<AppState>,
    Json(payload): Json<LoginRequest>,
) -> Result<Json<LoginResponse>, RegisterError> {
    let user = loggin_service::login_service_authenticate_user(
        State(state.clone()),
        &payload.email,
        &payload.password_hash,
    )
    .await?;

    let token = state.jwt_service.create_token(&user.id, &user.email)?;

    Ok(Json(LoginResponse {
        token,
        user_id: user.id.to_string(),
        email: user.email,
    }))
}

pub async fn register_user(
    State(state): State<AppState>,
    Json(payload): Json<RegisterUser>,
) -> Result<Json<Register>, RegisterError> {
    match register_service::register_user_email(&state, payload).await {
        Ok(user) => Ok(Json(user)),
        Err(e) => Err(e),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_register_user_struct() {
        let register = RegisterUser {
            email: "test@example.com".to_string(),
            password_hash: "TuPassword123!".to_string(),
            password_confirm: "ConfirmTuPassword123".to_string(),
        };

        assert_eq!(register.email, "test@example.com");
        assert!(register.email.contains("@"));
        assert!(register.email.contains("."));
    }
}
