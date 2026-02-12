use axum::extract::State;
use uuid::Uuid;

use crate::{
    argon::password_hash::{password_hash, password_verified_hash},
    db_conexion::pool_state::AppState,
    entidades::register::Register,
    errors::RegisterError,
    repository::{
        find_by_id_repository::find_by_id_repository,
        update_repository::update_user_password_repository,
    },
};

//use crate::argon::password_hash::password_hash;

pub async fn update_user_password_service(
    State(state): State<AppState>,
    id: Uuid,
    new_password_hash: String,
) -> Result<Register, RegisterError> {
    crate::validators::validate_password::validate_password(&new_password_hash)?;

    let current_user = find_by_id_repository(&state.db, id)
        .await
        .or_else(|_| Err(RegisterError::UserNotFound("User not found".to_string())))?;

    if password_verified_hash(&new_password_hash, &current_user.password_hash)? {
        return Err(RegisterError::InvalidPassword(
            "password debe ser diferente a la actual".to_string(),
        ));
    }

    let hash = password_hash(&new_password_hash);

    match update_user_password_repository(&state.db, id, hash).await {
        Ok(register) => Ok(register),
        Err(RegisterError::UserNotFound(msg)) => Err(RegisterError::UserNotFound(msg)),
        Err(RegisterError::DatabaseError(msg)) => Err(RegisterError::InternalServerError(format!(
            "database operation failed: {}",
            msg
        ))),
        Err(e) => Err(e),
    }
}
