use axum::extract::State;
use crate::db_conexion::pool_state::AppState;
use crate::entidades::register::Register;
use crate::errors::RegisterError;
use crate::repository::loggin_repository::loggin_repository;
use crate::argon::password_hash::password_verified_hash;

pub async fn login_service_authenticate_user(
    State(state): State<AppState>,
    email: &str,
    password: &str,
) -> Result<Register, RegisterError> {
    // 1. Buscar usuario por email
    let user = loggin_repository(&state.db, email).await?;
    
    // 2. Verificar contraseña
    if !password_verified_hash(password, &user.password_hash)? {
        return Err(RegisterError::InvalidCredentials);
    }
    
    // 3. Verificar si está activo
    if user.activo != Some(true) {
        return Err(RegisterError::UserInactive("User is inactive".to_string()));
    }
    
    Ok(user)
}