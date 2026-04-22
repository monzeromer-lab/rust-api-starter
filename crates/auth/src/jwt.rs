use std::time::Duration;

use chrono::Utc;
use common::{error::AuthErrorReason, AppError};
use jsonwebtoken::{
    decode, encode, errors::ErrorKind as JwtErrorKind, DecodingKey, EncodingKey, Header, Validation,
};
use serde::{Deserialize, Serialize};
use thiserror::Error;
use uuid::Uuid;

/// Claims embedded in access tokens.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Claims {
    /// Subject: the user's UUID.
    pub sub: String,
    /// Role name: "user" or "admin".
    pub role: String,
    /// Issued-at (Unix seconds).
    pub iat: i64,
    /// Expiry (Unix seconds).
    pub exp: i64,
    /// JWT ID.
    pub jti: String,
}

#[derive(Debug, Error)]
pub enum JwtError {
    #[error("token expired")]
    Expired,
    #[error("token invalid: {0}")]
    Invalid(String),
    #[error("encoding failed: {0}")]
    Encode(String),
    #[error("subject is not a valid UUID: {0}")]
    SubNotUuid(String),
}

impl JwtError {
    pub fn to_app_error(&self) -> AppError {
        match self {
            JwtError::Expired => AppError::unauthorized(AuthErrorReason::TokenExpired),
            _ => AppError::unauthorized(AuthErrorReason::TokenInvalid),
        }
    }
}

/// JWT issuance and validation. One instance shared across the app.
#[derive(Clone)]
pub struct JwtService {
    encoding_key: EncodingKey,
    decoding_key: DecodingKey,
    access_ttl: Duration,
    issuer: String,
}

impl JwtService {
    pub fn new(secret: &str, access_ttl: Duration) -> Self {
        Self {
            encoding_key: EncodingKey::from_secret(secret.as_bytes()),
            decoding_key: DecodingKey::from_secret(secret.as_bytes()),
            access_ttl,
            issuer: "rust-api-starter".into(),
        }
    }

    pub fn access_ttl(&self) -> Duration {
        self.access_ttl
    }

    /// Issue a signed access token for the given user id and role.
    pub fn issue_access(&self, user_id: &Uuid, role: &str) -> Result<String, JwtError> {
        let now = Utc::now().timestamp();
        let exp = now + self.access_ttl.as_secs() as i64;
        let claims = Claims {
            sub: user_id.to_string(),
            role: role.to_string(),
            iat: now,
            exp,
            jti: Uuid::new_v4().to_string(),
        };
        encode(&Header::default(), &claims, &self.encoding_key)
            .map_err(|e| JwtError::Encode(e.to_string()))
    }

    /// Decode and validate an access token. Checks signature and expiration.
    pub fn decode_access(&self, token: &str) -> Result<Claims, JwtError> {
        let validation = Validation::default();
        match decode::<Claims>(token, &self.decoding_key, &validation) {
            Ok(data) => Ok(data.claims),
            Err(e) => match e.kind() {
                JwtErrorKind::ExpiredSignature => Err(JwtError::Expired),
                _ => Err(JwtError::Invalid(e.to_string())),
            },
        }
    }

    /// Convenience: decode, map JWT errors to AppError, and parse sub into Uuid.
    pub fn authenticate(&self, token: &str) -> Result<(Uuid, String), AppError> {
        let claims = self.decode_access(token).map_err(|e| e.to_app_error())?;
        let id = Uuid::parse_str(&claims.sub).map_err(|_| {
            tracing::warn!(sub = %claims.sub, "jwt sub is not a valid UUID");
            AppError::unauthorized(AuthErrorReason::TokenInvalid)
        })?;
        Ok((id, claims.role))
    }

    pub fn issuer(&self) -> &str {
        &self.issuer
    }
}
