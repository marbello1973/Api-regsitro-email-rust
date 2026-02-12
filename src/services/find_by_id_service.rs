use crate::db_conexion::pool_state::AppState;
use crate::entidades::register::Register;
use crate::errors::RegisterError;
use crate::repository::find_by_id_repository::find_by_id_repository;

use axum::extract::State;
use uuid::Uuid;

pub async fn find_by_id_service(
    State(state): State<AppState>,
    id: Uuid,
) -> Result<Register, RegisterError> {
    let user = find_by_id_repository(&state.db, id).await?;
    Ok(user)
}
