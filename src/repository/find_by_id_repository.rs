use crate::entidades::register::Register;
use crate::errors::RegisterError;
use crate::repository::map_error::map_db_error;

use sqlx::PgPool;
use uuid::Uuid;

const QUERY_USER_BY_ID: &str = r#"
    SELECT * FROM register
    WHERE id = $1
"#;

pub async fn find_by_id_repository(pool: &PgPool, id: Uuid) -> Result<Register, RegisterError> {
    let user = sqlx::query_as::<_, Register>(QUERY_USER_BY_ID)
        .bind(id)
        .fetch_one(pool)
        .await
        .map_err(|error| map_db_error(error, &id.to_string()))?;
    Ok(user)
}
