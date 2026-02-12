use axum::{
    extract::{Path, State},
    Json,
};
use serde::Deserialize;
use uuid::Uuid;

use crate::{
    db_conexion::pool_state::AppState, entidades::register::Register, errors::RegisterError,
    services::delete_service::update_user_status_by_id_service,
};

#[derive(Deserialize)]
pub struct UpdateStatusRequest {
    activo: bool,
}

pub async fn update_user_status_by_id_handler(
    State(state): State<AppState>,
    Path(id): Path<Uuid>,
    Json(payload): Json<UpdateStatusRequest>,
) -> Result<Json<Register>, RegisterError> {
    let updated_register =
        update_user_status_by_id_service(State(state), id, payload.activo).await?;
    Ok(Json(updated_register))
}
