use crate::{entidades::register::Register, errors::RegisterError};
use sqlx::PgPool;
use uuid::Uuid;

const QUERY_UPDATE_PASSWORD_HASH: &str = r#"
    UPDATE register
    SET password_hash = $2,
        updated_at = NOW()
    WHERE id = $1
    RETURNING *"#;

pub async fn update_user_password_repository(
    pool: &PgPool,
    id: Uuid,
    new_password_hash: String,
) -> Result<Register, RegisterError> {
    let register = sqlx::query_as::<_, Register>(QUERY_UPDATE_PASSWORD_HASH)
        .bind(id)
        .bind(new_password_hash)
        .fetch_one(pool)
        .await
        .map_err(|error| match error {
            sqlx::Error::RowNotFound => RegisterError::UserNotFound("User not found".to_string()),
            _ => RegisterError::DatabaseError(error.to_string()),
        })?;

    Ok(register)
}
