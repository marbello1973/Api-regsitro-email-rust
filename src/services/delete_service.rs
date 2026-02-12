use axum::extract::State;
use uuid::Uuid;

use crate::{
    db_conexion::pool_state::AppState, entidades::register::Register, errors::RegisterError,
    repository::delete_repository::update_user_status_by_id_repository,
};

pub async fn update_user_status_by_id_service(
    State(state): State<AppState>,
    id: Uuid,
    status: bool,
) -> Result<Register, RegisterError> {
    match update_user_status_by_id_repository(&state.db, id, status).await {
        Ok(register) => Ok(register),
        Err(RegisterError::UserNotFound(msg)) => Err(RegisterError::UserNotFound(msg)),
        Err(RegisterError::DatabaseError(msg)) => Err(RegisterError::InternalServerError(format!(
            "database operation failed: {}",
            msg
        ))),
        Err(e) => Err(e),
    }
}
