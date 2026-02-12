use crate::errors::RegisterError;

pub fn map_db_error(error: sqlx::Error, email: &str) -> RegisterError {
    if let sqlx::Error::Database(db_err) = &error {
        if db_err.constraint() == Some("register_email_key") {
            return RegisterError::EmailAlreadyExists(email.to_string());
        }
    }
    RegisterError::DatabaseError(format!("Database error: {:?}", error))
}
