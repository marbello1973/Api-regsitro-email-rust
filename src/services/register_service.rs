use crate::argon::password_hash::password_hash;
use crate::db_conexion::pool_state::AppState;
use crate::entidades::register::{Register, RegisterUser};
use crate::errors::RegisterError;
use crate::repository::email_repository::{
    find_user_by_email_active_repository, getall_user_email_repository,
};
use crate::repository::{email_repository::email_exists, register_repository::insert_user};
use crate::validators::validate_password::validate_password_confirm;
use crate::validators::{validate_email::validate_email, validate_password::validate_password};

pub async fn register_user_email(
    state: &AppState,
    payload: RegisterUser,
) -> Result<Register, RegisterError> {
    validate_email(&payload.email)?;
    validate_password(&payload.password_hash)?;
    validate_password_confirm(&payload.password_hash, &payload.password_confirm)?;

    let email = payload.email.to_lowercase();

    match email_exists(&state.db, &email).await {
        Ok(true) => return Err(RegisterError::EmailAlreadyExists(email)),
        Ok(false) => {}
        Err(e) => return Err(e),
    }

    let hash = password_hash(&payload.password_hash);

    let user = insert_user(&state.db, &email, &hash).await?;

    Ok(user)
}

pub async fn find_user_by_email_active_service(
    state: &AppState,
    email: &str,
) -> Result<Register, RegisterError> {
    validate_email(email)?;
    match find_user_by_email_active_repository(&state.db, email).await? {
        Some(user) => Ok(user),
        None => Err(RegisterError::UserNotFound("Error".to_string())),
    }
}

pub async fn getall_user_email_service(state: &AppState) -> Result<Vec<Register>, RegisterError> {
    let users_email = getall_user_email_repository(&state.db)
        .await
        .map_err(|error| {
            tracing::error!("Error service user: {:?}", error);
            error
        })?;
    Ok(users_email)
}
