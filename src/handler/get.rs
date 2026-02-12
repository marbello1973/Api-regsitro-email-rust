use crate::db_conexion::pool_state::AppState;
use crate::entidades::register::Register;
use crate::errors::RegisterError;
use crate::services::find_by_id_service::find_by_id_service;
use crate::services::register_service::{
    find_user_by_email_active_service, getall_user_email_service,
};
use axum::extract::Path;
use axum::{
    extract::{Query, State},
    Json,
};

use serde::Deserialize;
use uuid::Uuid;

#[derive(Debug, Deserialize)]
pub struct EmailQuery {
    pub email: String,
}

pub async fn getall(State(state): State<AppState>) -> Result<Json<Vec<Register>>, RegisterError> {
    let user = getall_user_email_service(&state).await?;
    Ok(Json(user))
}

pub async fn find_user_by_email(
    State(state): State<AppState>,
    Query(params): Query<EmailQuery>,
) -> Result<Json<Register>, RegisterError> {
    let user = find_user_by_email_active_service(&state, &params.email).await?;
    Ok(Json(user))
}

pub async fn find_by_id_handler(
    State(state): State<AppState>,
    Path(id): Path<Uuid>,
) -> Result<Json<Register>, RegisterError> {
    let id = find_by_id_service(State(state), id).await?;
    Ok(Json(id))
}
