use axum::{
    extract::{Path, State},
    Json,
};
use serde::Deserialize;
use uuid::Uuid;

use crate::{
    db_conexion::pool_state::AppState, entidades::register::Register, errors::RegisterError,
    services::update_service::update_user_password_service,
};

#[derive(Deserialize)]
pub struct UpdateStatusRequest {
    password: String,
}

pub async fn update_user_password_handler(
    State(state): State<AppState>,
    Path(id): Path<Uuid>,
    Json(payload): Json<UpdateStatusRequest>,
) -> Result<Json<Register>, RegisterError> {
    let updated_password = update_user_password_service(State(state), id, payload.password).await?;
    Ok(Json(updated_password))
}
