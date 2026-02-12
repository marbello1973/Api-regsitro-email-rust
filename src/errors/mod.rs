//! Tipos de errores personalizados para el registro de usuarios.

use axum::{
    http::StatusCode,
    response::{IntoResponse, Response},
    Json,
};
use serde_json::json;
use thiserror::Error;
use validator::ValidationErrors;

#[derive(Debug, Error)]
pub enum RegisterError {
    #[error("Email invalid: {0}")]
    InvalidEmail(String),

    #[error("Password invalid: {0}")]
    InvalidPassword(String),

    #[error("Email already exists: {0}")]
    EmailAlreadyExists(String),

    #[error("Database error: {0}")]
    DatabaseError(String),

    #[error("Validation error: {0}")]
    ValidationError(ValidationErrors),

    #[error("User Not Found: {0}")]
    UserNotFound(String),

    #[error("Internal server error: {0}")]
    InternalServerError(String),

    #[error("Invalid credentials")]
    InvalidCredentials,

    #[error("User is inactive: {0}")]
    UserInactive(String),

    #[error("Unauthorized: {0}")]
    Unauthorized(String),
    

}

// Implementación para convertir ValidationError individual a RegisterError
impl From<validator::ValidationError> for RegisterError {
    fn from(error: validator::ValidationError) -> Self {
        // Convertir un ValidationError individual en ValidationErrors
        let mut errors: ValidationErrors = ValidationErrors::new();

        // Determinar el campo basado en el código del error
        let field: &str = field_name_from_error_code(error.code.as_ref());

        errors.add(field, error);
        RegisterError::ValidationError(errors)
    }
}

// Función auxiliar para mapear códigos de error a nombres de campo
fn field_name_from_error_code(code: &str) -> &'static str {
    match code {
        "email_required"
        | "email_missing_at"
        | "email_missing_dot_in_domain"
        | "email_invalid_local"
        | "email_consecutive_dots"
        | "email_empty_local"
        | "email_empty_domain"
        | "email_invalid_domain"
        | "email_domain_consecutive_dots"
        | "email_contains_spaces"
        | "email_local_too_long"
        | "email_too_long"
        | "email_invalid_rfc5322" => "email",
        // Códigos relacionados con la contraseña
        "password_do_not_match" | "password_confirm_required" => "password_confirm",
        "password_too_short" | "password_too_long" | "password_requirements" => "password",
        _ => "unknown",
    }
}

fn validation_message(error: &validator::ValidationError) -> String {
    error
        .message
        .as_ref()
        .map(|m| m.to_string())
        .unwrap_or_else(|| format!("Validation error: {}", error.code))
}

fn build_validation_error_json(
    field: &str,
    error: &validator::ValidationError,
) -> serde_json::Value {
    let mut obj: serde_json::Value = json!({
        "field": field,
        "code": error.code,
        "message": validation_message(error),
        "type": "validation_error"
    });
    if !error.params.is_empty() {
        obj["params"] = json!(error.params);
    }
    obj
}

fn build_validation_errors(errors: ValidationErrors) -> Vec<serde_json::Value> {
    errors
        .field_errors()
        .iter()
        .flat_map(|(field, field_errors)| {
            field_errors
                .iter()
                .map(move |err| build_validation_error_json(field, err))
        })
        .collect()
}

fn bad_request_error(body: serde_json::Value) -> Response {
    (StatusCode::BAD_REQUEST, Json(body)).into_response()
}

fn conflict_error(body: serde_json::Value) -> Response {
    (StatusCode::CONFLICT, Json(body)).into_response()
}

fn internal_error(body: serde_json::Value) -> Response {
    (StatusCode::INTERNAL_SERVER_ERROR, Json(body)).into_response()
}

fn not_found_error(body: serde_json::Value) -> Response {
    (StatusCode::NOT_FOUND, Json(body)).into_response()
}

impl From<validator::ValidationErrors> for RegisterError {
    fn from(error: validator::ValidationErrors) -> Self {
        let mut errors: ValidationErrors = ValidationErrors::new();
        for (field_name, vec_errs) in error.field_errors().into_iter() {
            let local_field = field_name_from_error_code(field_name.as_ref());
            for ve in vec_errs {
                errors.add(local_field, ve.clone());
            }
        }
        RegisterError::ValidationError(errors)
    }
}

impl IntoResponse for RegisterError {
    fn into_response(self) -> Response {
        match self {
            RegisterError::ValidationError(errors) => {
                let details = build_validation_errors(errors);
                bad_request_error(json!({
                    "error": {
                        "code": StatusCode::BAD_REQUEST.as_u16(),
                        "type": "validation_error",
                        "message": "Validation failed",
                        "details": details
                    }
                }))
            }

            RegisterError::InvalidEmail(message) => bad_request_error(json!({
                "error": {
                    "code": 400,
                    "type": "invalid_email",
                    "message": message
                }
            })),

            RegisterError::InvalidPassword(message) => bad_request_error(json!({
                "error": {
                    "code": 400,
                    "type": "invalid_password",
                    "message": message
                }
            })),

            RegisterError::EmailAlreadyExists(email) => conflict_error(json!({
                "error": {
                    "code": 409,
                    "type": "email_already_exists",
                    "message": format!("Email {} already exists", email)
                }
            })),

            RegisterError::DatabaseError(message) => {
                tracing::error!("Database error: {}", message);
                internal_error(json!({
                    "error": {
                        "code": 500,
                        "type": "database_error",
                        "message": "Internal server error"
                    }
                }))
            }

            RegisterError::UserNotFound(_) => not_found_error(json!({
                "error": {
                    "code": 404,
                    "type": "User Not Found",
                    "message": "User Not Found",
                }
            })),

            RegisterError::InternalServerError(_) => internal_error(json!({
                "error": {
                    "code": 500,
                    "type": "Internal Server Error",
                    "message": "Internal server error"
                }
            })),
            RegisterError::InvalidCredentials => (StatusCode::UNAUTHORIZED, Json(json!({
                "error": {
                    "code": 401,
                    "type": "invalid_credentials",
                    "message": "Invalid email or password"
                }
            }))).into_response(),
            RegisterError::UserInactive(message) => (StatusCode::FORBIDDEN, Json(json!({
                "error": {
                    "code": 403,
                    "type": "user_inactive",
                    "message": message
                }
            }))).into_response(),
            RegisterError::Unauthorized(message) => (StatusCode::UNAUTHORIZED, Json(json!({
                "error": {
                    "code": 401,
                    "type": "unauthorized",
                    "message": message
                }
            }))).into_response(),
        }
    }
}
