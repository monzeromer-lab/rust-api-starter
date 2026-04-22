//! Typed message-key constants and helpers for Fluent arguments.
//!
//! Using constants for message keys (instead of string literals scattered
//! across the codebase) makes it easy to find every caller of a given
//! translation and to catch typos at compile time.

/// Error message keys. Referenced by [`crate::AppError`] variants.
pub mod error {
    pub const NOT_FOUND: &str = "error-not-found";
    pub const UNAUTHORIZED: &str = "error-unauthorized";
    pub const FORBIDDEN: &str = "error-forbidden";
    pub const CONFLICT: &str = "error-conflict";
    pub const BAD_REQUEST: &str = "error-bad-request";
    pub const RATE_LIMITED: &str = "error-rate-limited";
    pub const INTERNAL: &str = "error-internal";
    pub const VALIDATION: &str = "error-validation";
}

/// Validation message keys. Used when translating `validator::ValidationErrors`.
pub mod validation {
    pub const EMAIL_INVALID: &str = "validation-email-invalid";
    pub const EMAIL_REQUIRED: &str = "validation-email-required";
    pub const PASSWORD_TOO_SHORT: &str = "validation-password-too-short";
    pub const PASSWORD_WEAK: &str = "validation-password-weak";
    pub const LENGTH_MIN: &str = "validation-length-min";
    pub const LENGTH_MAX: &str = "validation-length-max";
    pub const REQUIRED: &str = "validation-required";
}

/// Authentication-flow message keys.
pub mod auth {
    pub const INVALID_CREDENTIALS: &str = "auth-invalid-credentials";
    pub const TOKEN_EXPIRED: &str = "auth-token-expired";
    pub const TOKEN_INVALID: &str = "auth-token-invalid";
    pub const REFRESH_REUSED: &str = "auth-refresh-reused";
    pub const EMAIL_ALREADY_REGISTERED: &str = "auth-email-already-registered";
    pub const REGISTERED: &str = "auth-registered";
}

/// Shorthand for constructing [`fluent::FluentArgs`] with string/int values.
///
/// ```ignore
/// use common::fluent_args;
/// let args = fluent_args!("resource" => "User", "retry_after" => 12);
/// ```
#[macro_export]
macro_rules! fluent_args {
    ($($k:expr => $v:expr),* $(,)?) => {{
        let mut args = $crate::FluentArgs::new();
        $(
            args.set($k, $crate::FluentValue::from($v));
        )*
        args
    }};
}
