use validator::ValidateEmail;

use crate::errors::RegisterError;

pub fn validate_email(email: &str) -> Result<(), RegisterError> {
    if email.contains(' ') {
        return Err(RegisterError::InvalidEmail(
            "Email cannot contain spaces".to_string(),
        ));
    }

    if email.chars().any(|c| c.is_whitespace()) {
        return Err(RegisterError::InvalidEmail(
            "Email cannot contain whitespace characters".to_string(),
        ));
    }

    let email = email.trim();

    // Validate not empty first
    if email.is_empty() {
        return Err(RegisterError::InvalidEmail("Email is required".to_string()));
    }

    if email != email.to_lowercase() {
        return Err(RegisterError::InvalidEmail(
            "Email must be in lowercase".to_string(),
        ));
    }

    // Additional validation: must have @
    if !email.contains('@') {
        return Err(RegisterError::InvalidEmail(
            "Email must contain @ symbol".to_string(),
        ));
    }

    // Split and validate parts
    let parts: Vec<&str> = email.split('@').collect();
    if parts.len() != 2 {
        return Err(RegisterError::InvalidEmail(
            "Email must contain exactly one @ symbol".to_string(),
        ));
    }

    let local_part = parts[0];
    let domain = parts[1];

    // Validate local part
    if local_part.is_empty() {
        return Err(RegisterError::InvalidEmail(
            "Local part (before @) cannot be empty".to_string(),
        ));
    }

    if local_part.starts_with('.') || local_part.ends_with('.') {
        return Err(RegisterError::InvalidEmail(
            "Local part cannot start or end with a dot".to_string(),
        ));
    }

    if local_part.contains("..") {
        return Err(RegisterError::InvalidEmail(
            "Local part cannot have consecutive dots".to_string(),
        ));
    }

    // Validate domain
    if domain.is_empty() {
        return Err(RegisterError::InvalidEmail(
            "Domain (after @) cannot be empty".to_string(),
        ));
    }

    if domain.starts_with('.')
        || domain.ends_with('.')
        || domain.starts_with('-')
        || domain.ends_with('-')
    {
        return Err(RegisterError::InvalidEmail(
            "Domain cannot start or end with a dot or dash".to_string(),
        ));
    }

    // Verificar guión justo antes del punto (ej: "domain.-com")
    if domain.contains(".-") {
        return Err(RegisterError::InvalidEmail(
            "Domain cannot have dash right before dot".to_string(),
        ));
    }

    // Verificar punto justo después del guión (ej: "-.com" aunque raro)
    if domain.contains("-.") {
        return Err(RegisterError::InvalidEmail(
            "Domain cannot have dash right after dot".to_string(),
        ));
    }

    if !domain.contains('.') {
        return Err(RegisterError::InvalidEmail(
            "Domain appears incomplete. Missing a dot? Example: user@domain.com".to_string(),
        ));
    }

    if domain.starts_with('.') || domain.ends_with('.') {
        return Err(RegisterError::InvalidEmail(
            "Domain cannot start or end with a dot".to_string(),
        ));
    }

    if domain.contains("..") {
        return Err(RegisterError::InvalidEmail(
            "Domain cannot have consecutive dots".to_string(),
        ));
    }

    // Additional length validation
    if email.len() > 254 {
        return Err(RegisterError::InvalidEmail(
            "Email is too long (maximum 254 characters)".to_string(),
        ));
    }

    // Validate local part length
    if local_part.len() > 64 {
        return Err(RegisterError::InvalidEmail(
            "Local part is too long (maximum 64 characters)".to_string(),
        ));
    }

    // Final validation with validator crate (RFC 5322)
    if !email.validate_email() {
        return Err(RegisterError::InvalidEmail(
            "Invalid email format according to RFC 5322".to_string(),
        ));
    }

    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_validate_email_valid_emails() {
        // Emails válidos
        let valid_emails = vec![
            "test@example.com",
            "user.name@domain.co",
            "user123@company.org",
            "first.last@sub.domain.com",
            "email+tag@example.com",
        ];

        for email in valid_emails {
            let result = validate_email(email);
            assert!(
                result.is_ok(),
                "El email '{}' debería ser válido, pero obtuvo error: {:?}",
                email,
                result.err()
            );
        }
    }

    #[test]
    fn test_validate_email_invalid_emails() {
        let invalid_emails = vec![
            "test@examplecom",
            "testexample.com",
            "@example.com",
            "test@.com",
            "test@domain.",
            "test@domain..com",
            "test @domain.com",
            "",
            "invalid-email",
            "test@",
            "test@.com.",
            "test@-domain.com",
            "test@domain.-com",
        ];

        for email in invalid_emails {
            let result = validate_email(email);
            assert!(
                result.is_err(),
                "El email '{}' debería ser inválido, pero fue aceptado",
                email
            );

            // Verificar código de error específico
            if let Err(RegisterError::InvalidEmail(_)) = result {
                // Buscar en cualquier campo (no solo "email")
                if let Err(RegisterError::ValidationError(errors)) = result {
                    if let Some(field_errors) = errors.field_errors().get("email") {
                        let first_error = &field_errors[0];
                        assert!(
                            first_error.code.starts_with("email_"),
                            "Para email '{}' esperado código de error relacionado con email pero obtuvo '{}'",
                            email,
                            first_error.code
                        );
                    } else {
                        tracing::info!("Debería tener error en campo 'email' para '{}'", email);
                    }
                }
            } else {
                tracing::info!("Debería ser ValidationError para '{}'", email);
            }
        }
    }

    #[test]
    fn test_validate_email_specific_cases() {
        // Caso específico: "gmailcom" sin punto
        let result = validate_email("test@gmailcom");
        assert!(result.is_err(), "gmailcom sin punto debería ser inválido");

        // Verificar el mensaje de error específico
        if let Err(RegisterError::InvalidEmail(message)) = result {
            assert!(
                message.contains("gmailcom") || message.contains("Missing a dot"),
                "Mensaje de error debería mencionar 'gmailcom' o 'Missing a dot', pero obtuvo: {}",
                message
            );
        } else {
            tracing::info!("the InvalidEmail error for 'test@gmailcom' was not captured properly");
        }
    }

    #[test]
    fn test_validate_email_edge_cases() {
        let edge_cases = vec![
            ("test@192.168.1.1", true, None),
            ("test@localhost", false, Some("email_missing_dot_in_domain")),
            ("test@example", false, Some("email_missing_dot_in_domain")),
            ("a@b.c", true, None),
            (".hidden@domain.com", false, Some("email_invalid_local")),
            (
                "user..name@domain.com",
                false,
                Some("email_consecutive_dots"),
            ),
            (
                "user@domain..com",
                false,
                Some("email_domain_consecutive_dots"),
            ),
            ("test@sub.domain.com", true, None),
            ("test+tag@domain.com", true, None),
        ];

        for (email, expected_valid, expected_error_code) in edge_cases {
            let result = validate_email(email);
            if expected_valid {
                assert!(
                    result.is_ok(),
                    "Email '{}' debería ser válido pero obtuvo: {:?}",
                    email,
                    result.err()
                );
            } else {
                assert!(
                    result.is_err(),
                    "Email '{}' debería ser inválido pero fue aceptado",
                    email
                );

                // Verificar código de error si se especificó
                if let Some(expected_code) = expected_error_code {
                    if let Err(RegisterError::ValidationError(errors)) = &result {
                        if let Some(field_errors) = errors.field_errors().get("email") {
                            let first_error = &field_errors[0];
                            assert_eq!(
                                first_error.code, expected_code,
                                "Para email '{}' esperado código '{}' pero obtuvo '{}'",
                                email, expected_code, first_error.code
                            );
                        }
                    }
                }
            }
        }
    }

    #[test]
    fn test_validate_email_spaces() {
        // Emails con espacios deben ser inválidos
        let emails_with_spaces = vec![
            ("test @domain.com", "email_contains_spaces"),
            ("test@ domain.com", "email_contains_spaces"),
            ("test @ domain.com", "email_contains_spaces"),
            ("te st@domain.com", "email_contains_spaces"),
            ("test@dom ain.com", "email_contains_spaces"),
        ];

        for (email, expected_error_code) in emails_with_spaces {
            let result = validate_email(email);
            assert!(
                result.is_err(),
                "Email con espacios '{}' debería ser inválido",
                email
            );

            // Verificar código específico
            if let Err(RegisterError::ValidationError(errors)) = result {
                if let Some(field_errors) = errors.field_errors().get("email") {
                    let first_error = &field_errors[0];
                    assert_eq!(
                        first_error.code, expected_error_code,
                        "Para email '{}' esperado código '{}' pero obtuvo '{}'",
                        email, expected_error_code, first_error.code
                    );
                }
            }
        }
    }

    #[test]
    fn test_validate_email_empty_local_or_domain() {
        let invalid_emails = vec![
            ("@domain.com", "email_empty_local"),
            ("local@", "email_empty_domain"),
            ("@", "email_empty_local"),
        ];

        for (email, expected_error_code) in invalid_emails {
            let result = validate_email(email);
            assert!(result.is_err(), "Email '{}' debería ser inválido", email);

            // Verificar código específico
            if let Err(RegisterError::ValidationError(errors)) = result {
                if let Some(field_errors) = errors.field_errors().get("email") {
                    let first_error = &field_errors[0];
                    assert_eq!(
                        first_error.code, expected_error_code,
                        "Para email '{}' esperado código '{}' pero obtuvo '{}'",
                        email, expected_error_code, first_error.code
                    );
                }
            }
        }
    }

    #[test]
    fn test_validate_email_length_limits() {
        // 1. Test email demasiado largo
        let long_email = "a".repeat(255) + "@example.com"; // Más de 254 chars
        let result = validate_email(&long_email);
        assert!(result.is_err(), "Email > 254 chars debería ser inválido");

        // 2. Test local part demasiado largo
        let long_local = "a".repeat(65) + "@example.com"; // Más de 64 chars en local
        let result = validate_email(&long_local);
        assert!(
            result.is_err(),
            "Local part > 64 chars debería ser inválido"
        );

        // 3. Test email válido cerca del límite
        let valid_local = "a".repeat(64); // Exactamente 64 chars
        let valid_domain = "example.com";
        let valid_email = format!("{}@{}", valid_local, valid_domain);
        let result = validate_email(&valid_email);
        assert!(
            result.is_ok(),
            "Email válido debería pasar: {:?}",
            result.err()
        );

        // 4. Test dominio muy largo (sin punto es inválido de todos modos)
        let long_domain_no_dot = "b".repeat(100);
        let bad_email = format!("test@{}", long_domain_no_dot);
        let result = validate_email(&bad_email);
        // Debería fallar por falta de punto, no por longitud
        assert!(result.is_err(), "Dominio sin punto debería ser inválido");
    }

    #[test]
    fn test_validate_email_trim() {
        // Emails con espacios al inicio/final deben ser inválidos
        let emails_with_whitespace = vec![
            "  test@example.com",
            "test@example.com  ",
            "\ttest@example.com\t",
            "\ntest@example.com\n",
            "  test@example.com  ",
        ];

        for email in emails_with_whitespace {
            let result = validate_email(email);
            assert!(
                result.is_err(),
                "Email '{}' con espacios al inicio/final debería ser inválido",
                email
            );
            if let Err(RegisterError::InvalidEmail(message)) = result {
                assert!(
                    message.contains("spaces") || message.contains("space"),
                    "Mensaje de error debería mencionar espacios, pero obtuvo: {}",
                    message
                );
            }
        }

        let email_iternal_space = vec![
            "test @example.com",
            "test@ example.com",
            "test@exam ple.com",
            "test @ example.com",
            "test@example .com",
        ];
        for email in email_iternal_space {
            let result = validate_email(email);
            assert!(
                result.is_err(),
                "Email '{}' con espacios internos debería ser inválido",
                email
            );
        }

        let emails_with_other_whitespace = vec![
            "\ttest@example.com",
            "test@example.com\t",
            "\ntest@example.com",
        ];

        for email in emails_with_other_whitespace {
            let result = validate_email(email);
            // Estos pueden ser válidos o inválidos dependiendo de si quieres rechazar tabs/newlines
            println!("Email '{}' (con tab/newline): {:?}", email, result);
        }

        // Email VÁLIDO sin espacios
        let valid_email = "test@example.com";
        let result = validate_email(valid_email);
        assert!(
            result.is_ok(),
            "Email válido sin espacios debería pasar: {:?}",
            result.err()
        );

        // Email válido con puntos pero sin espacios
        let valid_with_dots = "first.last@company.co.uk";
        let result = validate_email(valid_with_dots);
        assert!(
            result.is_ok(),
            "Email con puntos debería pasar: {:?}",
            result.err()
        );
    }

    #[test]
    fn test_validate_email_consecutive_dots() {
        // Casos específicos de puntos consecutivos
        let test_cases = vec![
            ("user..name@domain.com", "email_consecutive_dots"),
            ("user.name@domain..com", "email_domain_consecutive_dots"),
            ("user...name@domain.com", "email_consecutive_dots"),
            ("user.name@domain...com", "email_domain_consecutive_dots"),
        ];

        for (email, expected_error_code) in test_cases {
            let result = validate_email(email);
            assert!(
                result.is_err(),
                "Email '{}' con puntos consecutivos debería ser inválido",
                email
            );

            if let Err(RegisterError::ValidationError(errors)) = result {
                if let Some(field_errors) = errors.field_errors().get("email") {
                    let first_error = &field_errors[0];
                    assert_eq!(
                        first_error.code, expected_error_code,
                        "Para email '{}' esperado código '{}' pero obtuvo '{}'",
                        email, expected_error_code, first_error.code
                    );
                }
            }
        }
    }

    #[test]
    fn test_validate_email_domain_with_dash() {
        // Dominios con guión válidos/inválidos
        let test_cases = vec![
            ("test@my-domain.com", true),
            ("test@-domain.com", false),
            ("test@domain-.com", false),
            ("test@sub-domain.example.com", true),
        ];

        for (email, expected_valid) in test_cases {
            let result = validate_email(email);
            if expected_valid {
                assert!(
                    result.is_ok(),
                    "Email '{}' debería ser válido pero obtuvo: {:?}",
                    email,
                    result.err()
                );
            } else {
                assert!(
                    result.is_err(),
                    "Email '{}' debería ser inválido pero fue aceptado",
                    email
                );
            }
        }
    }
}
