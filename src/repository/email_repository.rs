use crate::entidades::register::Register;
use crate::errors::RegisterError;
use crate::repository::map_error::map_db_error;
use sqlx::PgPool;

const QUERY_EXISTING_EMAIL: &str = r#"
    SELECT 
    COUNT(*) 
    FROM register 
    WHERE email = $1"#;

const QUERY_GET_USER_BY_EMAIL: &str = r#"
    SELECT id, 
            email, 
            password_hash, 
            password_version, 
            email_verified, 
            created_at, 
            updated_at, 
            activo 
    FROM register 
    WHERE email = $1"#;
//    AND activo = true"#;

const GET_ALL_USER_EMAIL: &str = "SELECT * FROM register";

pub async fn getall_user_email_repository(pool: &PgPool) -> Result<Vec<Register>, RegisterError> {
    let email_users = sqlx::query_as::<_, Register>(GET_ALL_USER_EMAIL)
        .fetch_all(pool)
        .await
        .map_err(|e| {
            tracing::error!("Error register {}", e);
            RegisterError::InternalServerError("Error".to_string())
        })?;

    Ok(email_users)
}

pub async fn email_exists(pool: &PgPool, email: &str) -> Result<bool, RegisterError> {
    let count: i64 = sqlx::query_scalar::<_, i64>(QUERY_EXISTING_EMAIL)
        .bind(email)
        .fetch_one(pool)
        .await
        .map_err(|error| map_db_error(error, email))?;
    Ok(count > 0)
}

pub async fn find_user_by_email_active_repository(
    pool: &PgPool,
    email: &str,
) -> Result<Option<Register>, RegisterError> {
    let user_email = sqlx::query_as::<_, Register>(QUERY_GET_USER_BY_EMAIL)
        .bind(email)
        .fetch_optional(pool)
        .await
        .map_err(|error| map_db_error(error, email))?;

    Ok(user_email)
}
