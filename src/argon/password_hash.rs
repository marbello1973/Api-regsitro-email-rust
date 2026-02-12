use argon2::{
    password_hash::{rand_core::OsRng, PasswordHash, PasswordHasher, PasswordVerifier, SaltString},
    Algorithm, Argon2, Params, /*PasswordHash, PasswordVerifier*/ Version,
};

use crate::errors::RegisterError;

pub fn password_hash(password: &str) -> String {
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

pub fn password_verified_hash(password: &str, hash_from_db: &str) -> Result<bool, RegisterError> {
    let parsed_hash = PasswordHash::new(hash_from_db)
        .map_err(|_| RegisterError::InternalServerError("Error parser hash db".to_string()))?;
    let argon = Argon2::default();

    match argon.verify_password(password.as_bytes(), &parsed_hash) {
        Ok(_) => Ok(true),
        Err(argon2::password_hash::Error::Password) => Ok(false),
        Err(error) => Err(RegisterError::InternalServerError(format!(
            "Error verified: {}",
            error
        ))),
    }
}
