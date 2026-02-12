use crate::entidades::register::Register;
use crate::errors::RegisterError;
use crate::repository::map_error::map_db_error;

use sqlx::PgPool;

const QUERY_REGISTER_USER: &str = r#"
    INSERT INTO register (email, password_hash) 
    VALUES ($1, $2) 
    RETURNING *"#;

pub async fn insert_user(
    pool: &PgPool,
    email: &str,
    hash: &str,
) -> Result<Register, RegisterError> {
    let user = sqlx::query_as::<_, Register>(QUERY_REGISTER_USER)
        .bind(email.to_lowercase())
        .bind(hash)
        .fetch_one(pool)
        .await
        .map_err(|error| map_db_error(error, email))?;
    Ok(user)
}
