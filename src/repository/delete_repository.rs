use crate::{entidades::register::Register, errors::RegisterError};
use sqlx::PgPool;
use uuid::Uuid;

const QUERY_FIND_USER_BY_ID: &str = r#"
    UPDATE register
    SET activo = $2,
        updated_at = NOW()
    WHERE id = $1
    RETURNING *"#;

pub async fn update_user_status_by_id_repository(
    pool: &PgPool,
    id: Uuid,
    status: bool,
) -> Result<Register, RegisterError> {
    let register = sqlx::query_as::<_, Register>(QUERY_FIND_USER_BY_ID)
        .bind(id)
        .bind(status)
        .fetch_one(pool)
        .await
        .map_err(|error| match error {
            sqlx::Error::RowNotFound => RegisterError::UserNotFound("User not found".to_string()),
            _ => RegisterError::DatabaseError(error.to_string()),
        })?;

    Ok(register)
}
