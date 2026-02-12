use crate::errors::RegisterError;
use chrono::{Duration, Utc};
use jsonwebtoken::{decode, encode, DecodingKey, EncodingKey, Header, Validation};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

#[derive(Debug, Serialize, Deserialize)]
pub struct Claims {
    pub sub: String,
    pub exp: usize,
    pub iat: usize,
    pub email: String,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct JwtService {
    pub token: String,
}

impl JwtService {
    pub fn new(token: String) -> Self {
        Self { token }
    }

    pub fn create_token(&self, id: &Uuid, email: &str) -> Result<String, RegisterError> {
        let expiration = Utc::now()
            .checked_add_signed(Duration::hours(24))
            .expect("valid timestamp")
            .timestamp() as usize;

        let claims = Claims {
            sub: id.to_string(),
            exp: expiration as usize,
            iat: Utc::now().timestamp() as usize,
            email: email.to_string(),
        };

        encode(
            &Header::default(),
            &claims,
            &EncodingKey::from_secret(self.token.as_ref()),
        )
        .map_err(|error| {
            RegisterError::InternalServerError(format!("Failed to create token: {}", error))
        })
    }

    pub fn validate_token(&self, token: &str) -> Result<Claims, RegisterError> {
        decode::<Claims>(
            token,
            &DecodingKey::from_secret(self.token.as_ref()),
            &Validation::default(),
        )
        .map(|data| data.claims)
        .map_err(|error| RegisterError::Unauthorized(format!("Invalid token: {}", error)))
    }
}

