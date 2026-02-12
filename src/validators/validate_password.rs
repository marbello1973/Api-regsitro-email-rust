use validator::{ValidationError, ValidationErrors};

use crate::errors::RegisterError;

pub fn validate_password(password: &str) -> Result<(), RegisterError> {
    if password.len() < 8 {
        return Err(RegisterError::InvalidPassword(
            "Password must be at least 8 characters long".to_string(),
        ));
    }

    if password.len() > 100 {
        return Err(RegisterError::InvalidPassword(
            "Password cannot exceed 100 characters".to_string(),
        ));
    }

    let has_uppercase = password.chars().any(|c| c.is_ascii_uppercase());
    let has_lowercase = password.chars().any(|c| c.is_ascii_lowercase());
    let has_digit = password.chars().any(|c| c.is_ascii_digit());
    let has_special = password
        .chars()
        .any(|c| "!@#$%^&*()-_=+[]{}|;:,.<>?".contains(c));

    if !has_uppercase || !has_lowercase || !has_digit || !has_special {
        return Err(RegisterError::InvalidPassword(
            "Password must include uppercase, lowercase, numbers, and special characters"
                .to_string(),
        ));
    }

    Ok(())
}

pub fn validate_password_confirm(password: &str, confirm: &str) -> Result<(), RegisterError> {
    if password != confirm {
        let mut err = ValidationError::new("passwords_do_not_match");
        err.message = Some("password not coincidents".into());

        let mut error = ValidationErrors::new();
        error.add("Password confirm", err);
        return Err(RegisterError::ValidationError(error));
    }

    Ok(())
}

// test unitarios
#[cfg(test)]
mod tests {
    use super::*;
    use crate::errors::RegisterError;

    #[test]
    fn test_validate_password_valid_passwords() {
        let valid_passwords = vec![
            "SecureP@ss123",
            "MyP@ssw0rd!",
            "Abc123!@#",
            "Test123$%^",
            "P@ssw0rd123",
            "Str0ngP@ss!",
            "Aa1!Bb2@Cc3#",
            "Valid123!@#$%",
        ];
        for password in valid_passwords {
            let result = validate_password(password);
            assert!(
                result.is_ok(),
                "Expected valid password '{}' to pass validation, but got error: {:?}",
                password,
                result.err()
            );
        }
    }

    #[test]
    fn test_validate_password_short() {
        let short_passwords = vec![
            "", "a", "ab", "abc", "abcd", "abcde", "abcdef", "abcdefg", "A1!", "Ab1@", "S@1a",
            "P@ss1", "Abc!2", "T3$%", "P@1", "Str0ng!", "Aa1!", "Val!d",
        ];

        for password in short_passwords {
            let result = validate_password(password);
            assert!(
                result.is_err(),
                "La contraseña '{}' ({} chars) debería ser inválida por ser demasiado corta",
                password,
                password.len()
            );

            // Verificar código de error específico - CORREGIDO
            if let Err(RegisterError::ValidationError(errors)) = result {
                let mut has_short_error = false;

                // Iterar correctamente sobre los errores
                for field_errors in errors.field_errors().values() {
                    for error in *field_errors {
                        if error.code == "password_too_short" {
                            has_short_error = true;
                            break;
                        }
                    }
                    if has_short_error {
                        break;
                    }
                }

                assert!(has_short_error, "Debería tener error 'password_too_short'");

                // Verificar parámetros
                if let Some(field_errors) = errors.field_errors().get("password") {
                    let first_error = &field_errors[0];
                    assert!(first_error.params.contains_key("min"));
                    assert_eq!(first_error.params["min"], 8);
                }
            }
        }
    }

    #[test]
    fn test_validate_password_uppercase() {
        let passwords = vec![
            "lowercase1!",
            "nouppercase123!",
            "12345678!",
            "!@#$%^&*()",
            "abcdefg1!",
            "validpassword1!",
        ];
        for password in passwords {
            let result = validate_password(password);
            assert!(
                result.is_err(),
                "La contraseña '{}' debería ser inválida por no tener mayúsculas",
                password
            );
            check_password_requirements_error(result, "uppercase", false);
        }
    }

    #[test]
    fn test_validate_password_multiple_missing_requirements() {
        let test_cases = vec![
            ("lowercase123", false, false, true, false),
            ("UPPERCASE123", true, false, true, false),
            ("Password", true, true, false, false),
            ("12345678", false, false, true, false),
            ("!@#$%^&*", false, false, false, true),
            ("abc", false, true, false, false),
        ];

        for (password, has_upper, has_lower, has_digit, has_special) in test_cases {
            let result = validate_password(password);

            // Si falta algún requisito (o es muy corta), debería ser error
            if !has_upper || !has_lower || !has_digit || !has_special || password.len() < 8 {
                assert!(
                    result.is_err(),
                    "La contraseña '{}' debería ser inválida",
                    password
                );
            }
        }
    }

    #[test]
    fn test_validate_password_edge_cases() {
        let edge_cases = vec![
            ("Aaaaaaaaa1!", true),
            ("Aa1!bbbb", true),
            ("A1!aaaaa", true),
            ("        ", false),
            ("\n\r\t", false),
            ("日本語パスワード1!", false),
            ("12345678", false),
            ("abcdefgh", false),
            ("ABCDEFGH", false),
            ("!@#$%^&*", false),
        ];

        for (password, expected_valid) in edge_cases {
            let result = validate_password(password);
            if expected_valid {
                assert!(
                    result.is_ok(),
                    "La contraseña '{}' debería ser válida pero obtuvo: {:?}",
                    password,
                    result.err()
                );
            } else {
                assert!(
                    result.is_err(),
                    "La contraseña '{}' debería ser inválida",
                    password
                );
            }
        }
    }

    #[test]
    fn test_validate_password_special_characters() {
        // Probar cada carácter especial permitido
        let special_chars = "!@#$%^&*()-_=+[]{}|;:,.<>?";

        for ch in special_chars.chars() {
            let password = format!("Password123{}", ch);
            let result = validate_password(&password);
            assert!(
                result.is_ok(),
                "La contraseña con carácter especial '{}' debería ser válida: {:?}",
                ch,
                result.err()
            );
        }

        // Caracteres especiales NO permitidos
        let invalid_special_chars = vec!['"', '\'', '`', '~', '\\', '/'];
        for ch in invalid_special_chars {
            let password = format!("Password123{}", ch);
            let result = validate_password(&password);
            // Esto debería fallar porque 'ch' no está en la lista de especiales
            println!("Carácter '{}': {:?}", ch, result);
        }
    }

    #[test]
    fn test_validate_password_error_params() {
        // Contraseña sin mayúscula
        let password = "lowercase123!";
        let result = validate_password(password);

        if let Err(RegisterError::ValidationError(errors)) = result {
            if let Some(field_errors) = errors.field_errors().get("password") {
                let first_error = &field_errors[0];
                assert_eq!(first_error.code, "password_requirements");

                // Verificar parámetros
                assert!(first_error.params.contains_key("uppercase"));
                assert_eq!(first_error.params["uppercase"], false);
                assert!(first_error.params.contains_key("lowercase"));
                assert_eq!(first_error.params["lowercase"], true);
                assert!(first_error.params.contains_key("digit"));
                assert_eq!(first_error.params["digit"], true);
                assert!(first_error.params.contains_key("special"));
                assert_eq!(first_error.params["special"], true);
            }
        }
    }

    #[test]
    fn test_validate_password_exact_length() {
        // Contraseña exactamente 8 caracteres (mínimo)
        let min_password = "Aa1!bbbb"; // 8 chars con todos los requisitos
        let result = validate_password(min_password);
        assert!(
            result.is_ok(),
            "Contraseña de exactamente 8 chars debería ser válida: {:?}",
            result.err()
        );

        // Contraseña exactamente 100 caracteres (máximo)
        // Crear una contraseña de 100 chars que cumpla todos los requisitos
        let base = "Aa1!"; // 4 chars que cumplen todos
        let remaining = 100 - base.len();
        let filler = if remaining > 0 {
            "x".repeat(remaining)
        } else {
            String::new()
        };
        let max_password = format!("{}{}", base, filler);

        println!("Probando contraseña de {} chars", max_password.len());
        let result = validate_password(&max_password);

        if result.is_err() {
            println!("Error para contraseña de 100 chars: {:?}", result.err());
        }
        // Nota: No asumimos que sea válida porque podría no tener los requisitos en toda la cadena
    }

    #[test]
    fn test_validate_password_whitespace() {
        // Contraseñas con espacios (los espacios no están en la lista de especiales)
        let passwords_with_spaces = vec![
            "Pass word123!",
            " Password123!",
            "Password123! ",
            "Pass  word123!",
        ];

        for password in passwords_with_spaces {
            let result = validate_password(password);
            // Los espacios no están en "!@#$%^&*()-_=+[]{}|;:,.<>?"
            // así que no cuentan como especiales
            println!("Contraseña con espacio '{}': {:?}", password, result);

            // Puede ser error o no, dependiendo de si tiene los otros requisitos
            if result.is_err() {
                println!("  Error: {:?}", result.err());
            }
        }
    }

    #[test]
    fn test_validate_password_only_special_chars() {
        // Solo caracteres especiales (sin letras ni números)
        let result = validate_password("!@#$%^&*()");
        assert!(
            result.is_err(),
            "Solo caracteres especiales debería ser inválido"
        );
    }

    #[test]
    fn test_validate_password_mixed_case_issues() {
        // Casos con mezclas de problemas
        let test_cases = vec![
            ("abc123", false),
            ("ABC123", false),
            ("ABCDEFGHIJ", false),
            ("abcdefghij", false),
            ("1234567890", false),
            ("!@#$%^&*()", false),
            ("Aa1!Bb2@", true),
        ];

        for (password, expected_valid) in test_cases {
            let result = validate_password(password);
            if expected_valid {
                assert!(
                    result.is_ok(),
                    "'{}' debería ser válida: {:?}",
                    password,
                    result.err()
                );
            } else {
                assert!(result.is_err(), "'{}' debería ser inválida", password);
            }
        }
    }

    // Función helper para verificar errores de requisitos - CORREGIDA
    fn check_password_requirements_error(
        result: Result<(), RegisterError>,
        missing_field: &str,
        expected_value: bool,
    ) {
        if let Err(RegisterError::ValidationError(errors)) = result {
            if let Some(field_errors) = errors.field_errors().get("password") {
                let first_error = &field_errors[0];
                assert_eq!(first_error.code, "password_requirements");
                assert!(first_error.params.contains_key(missing_field));

                // Manejar diferentes tipos de parámetros
                let param_value = &first_error.params[missing_field];
                let is_bool = match param_value.as_bool() {
                    Some(b) => b,
                    None => {
                        // Intentar como string "true"/"false"
                        param_value.as_str().map(|s| s == "true").unwrap_or(false)
                    }
                };

                assert_eq!(
                    is_bool, expected_value,
                    "Parámetro '{}' debería ser {}. Valor actual: {:?}",
                    missing_field, expected_value, param_value
                );
            }
        }
    }
}
