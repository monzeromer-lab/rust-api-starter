use argon2::{
    password_hash::{rand_core::OsRng, PasswordHash, PasswordHasher, PasswordVerifier, SaltString},
    Argon2,
};
use common::{AppError, ErrorKind};

/// Hash a password using argon2id with OWASP-recommended defaults.
///
/// Returns the PHC-formatted hash string suitable for direct storage in the
/// `users.password_hash` column.
pub fn hash_password(plain: &str) -> Result<String, AppError> {
    let salt = SaltString::generate(&mut OsRng);
    let hasher = Argon2::default();
    hasher
        .hash_password(plain.as_bytes(), &salt)
        .map(|h| h.to_string())
        .map_err(|e| {
            tracing::error!(error = %e, "argon2 hash failed");
            AppError::internal()
        })
}

/// Verify a plain-text password against the stored PHC hash. Constant-time on
/// success by design of the argon2 implementation.
pub fn verify_password(plain: &str, hash: &str) -> bool {
    match PasswordHash::new(hash) {
        Ok(parsed) => Argon2::default()
            .verify_password(plain.as_bytes(), &parsed)
            .is_ok(),
        Err(e) => {
            tracing::warn!(error = %e, "password hash is malformed");
            false
        }
    }
}

/// Additional strength check beyond the validator crate's `length(min = 8)`.
/// Per PRD FR-AUTH-01: at least one numeric character required.
pub fn check_password_strength(password: &str) -> Result<(), AppError> {
    if !password.chars().any(|c| c.is_ascii_digit()) {
        return Err(AppError::new(ErrorKind::Validation {
            errors: vec![common::FieldError {
                field: "password".into(),
                code: "validation-password-weak".into(),
                message: None,
                params: {
                    let mut m = serde_json::Map::new();
                    m.insert("field".into(), serde_json::Value::String("password".into()));
                    m
                },
            }],
        }));
    }
    Ok(())
}
