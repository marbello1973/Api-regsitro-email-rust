use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use sqlx::FromRow;
use uuid::Uuid;

#[derive(Debug, Serialize, Deserialize, FromRow, Clone)]
pub struct Register {
    pub id: Uuid,
    pub email: String,
    pub password_hash: String,
    pub password_version: i32,
    pub email_verified: bool,
    pub created_at: Option<DateTime<Utc>>,
    pub updated_at: Option<DateTime<Utc>>,
    pub activo: Option<bool>,
}

#[derive(Debug, Serialize, Deserialize, FromRow, Clone)]
pub struct RegisterUser {
    pub email: String,
    pub password_hash: String,
    pub password_confirm: String,
}

#[cfg(test)]
mod tests {
    use super::*;
    use argon2::{
        password_hash::{rand_core::OsRng, PasswordHasher, SaltString},
        Algorithm, Argon2, Params, PasswordHash, Version,
    };

    fn test_generate_argon_hash(password: &str) -> String {
        let salt = SaltString::generate(&mut OsRng);
        let argon = Argon2::new(
            Algorithm::Argon2id,
            Version::V0x13,
            Params::new(1024, 1, 1, None).unwrap(),
        );

        argon
            .hash_password(password.as_bytes(), &salt)
            .unwrap()
            .to_string()
    }

    #[test]
    fn test_register_struct() {
        let now = Utc::now();
        let id = Uuid::new_v4();
        let password = "TestPassword123!";
        let hash = test_generate_argon_hash(password);
        let register = Register {
            id,
            email: "test@example.com".to_string(),
            password_hash: hash.clone(),
            password_version: 1,
            email_verified: false,
            created_at: Some(now),
            updated_at: Some(now),
            activo: Some(true),
        };

        assert_eq!(register.email, "test@example.com");
        assert_eq!(register.email_verified, false);
        assert!(register.email.contains("@"));
        assert!(register.email.contains("."));
        assert_eq!(register.password_version, 1);
        assert!(register.activo.unwrap());
    }

    #[test]
    fn test_register_user_struct() {
        let password = "TestPassword123!";
        let hash = test_generate_argon_hash(password);

        let register_user = RegisterUser {
            email: "test@example.com".to_string(),
            password_hash: hash.clone(),
            password_confirm: hash.clone(),
        };

        assert_eq!(register_user.email, "test@example.com");
        assert!(register_user.password_hash.starts_with("$argon2"));
        assert!(register_user.password_hash.contains("$"));
        let parsed_hash = PasswordHash::new(&register_user.password_hash).unwrap();
        assert_eq!(parsed_hash.algorithm.as_str(), "argon2id");
        println!("Hash Argon2 generado: {}", register_user.password_hash);
        println!("Longitud: {} caracteres", register_user.password_hash.len());

        // argon se divide en varias partes, verificar argon2id$v=19$m=...$t=...$p=...$salt$h
        let parts: Vec<&str> = register_user.password_hash.split('$').collect();
        assert!(parts.len() >= 6);
        assert_eq!(parts[1], "argon2id");
    }
}
