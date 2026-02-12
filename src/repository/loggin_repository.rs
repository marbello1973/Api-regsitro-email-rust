use crate::entidades::register::Register;
use crate::errors::RegisterError;
use crate::repository::map_error::map_db_error;

use sqlx::PgPool;

const QUERY_LOGGIN_USER: &str = r#"
    SELECT id, email, password_hash, password_version, email_verified, activo, created_at, updated_at  
    FROM register
    WHERE email = $1 
    AND activo = true"#;

pub async fn loggin_repository(pool: &PgPool, email: &str) -> Result<Register, RegisterError> {
    let loggin = sqlx::query_as::<_, Register>(QUERY_LOGGIN_USER)
        .bind(email)
        .fetch_optional(pool)
        .await
        .map_err(|error| map_db_error(error, email))?;

    match loggin {
        Some(user) => Ok(user),
        None => Err(RegisterError::UserNotFound("User not found".to_string())),
    }
}
