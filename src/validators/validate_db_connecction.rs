use crate::errors::RegisterError;

use sqlx::PgPool;

#[allow(dead_code)]
pub async fn validate_pool_connection(pool: &PgPool) -> Result<(), RegisterError> {
    sqlx::query("SELECT 1")
        .execute(pool)
        .await
        .map_err(|err| RegisterError::DatabaseError(err.to_string()))?;
    Ok(())
}

#[cfg(test)]
mod tests {

    use super::*;
    use crate::db_conexion::pool::connection_pool;

    #[tokio::test]
    async fn test_validate_pool_connection() {
        let pool = match connection_pool(None).await {
            Ok(pool) => pool,
            Err(err) => panic!("Failed to create pool: {}", err),
        };

        let result = validate_pool_connection(&pool).await;
        assert!(result.is_ok(), "Connection success");
    }

    #[tokio::test]
    async fn test_validate_error_maping() {
        let pool = connection_pool(Some("postgres://postgres:postgres@localhost:5432/fake")).await;
        assert!(pool.is_err());
    }
}
