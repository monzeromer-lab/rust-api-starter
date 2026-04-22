use actix_web::http::StatusCode;
use actix_web::{HttpResponse, ResponseError};
use fluent::{FluentArgs, FluentValue};
use serde::{Deserialize, Serialize};
use unic_langid::LanguageIdentifier;
use utoipa::ToSchema;

use crate::i18n::try_i18n;

/// Convenience alias used throughout the workspace.
pub type Result<T, E = AppError> = std::result::Result<T, E>;

/// One structured validation failure for a single field.
#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
pub struct FieldError {
    #[schema(example = "email")]
    pub field: String,
    /// Fluent message key (e.g. `validation-email-invalid`).
    #[schema(example = "validation-email-invalid")]
    pub code: String,
    /// Localized, rendered message. Populated at response time.
    #[serde(skip_serializing_if = "Option::is_none")]
    #[schema(example = "email must be a valid email address")]
    pub message: Option<String>,
    /// Arguments passed into the Fluent message (rendered as JSON in the response).
    #[serde(skip_serializing_if = "serde_json::Map::is_empty")]
    #[schema(value_type = Object)]
    pub params: serde_json::Map<String, serde_json::Value>,
}

/// Localized error response envelope returned on every 4xx/5xx.
///
/// The JSON shape is stable across versions and locales. Clients should
/// branch on `code` (a stable English identifier) and display `message`
/// (localized per the request's `Accept-Language`).
#[derive(Debug, Serialize, Deserialize, ToSchema)]
pub struct ErrorResponse {
    pub error: ErrorBody,
}

#[derive(Debug, Serialize, Deserialize, ToSchema)]
pub struct ErrorBody {
    /// Stable English identifier, safe for client-side switching.
    #[schema(example = "not_found")]
    pub code: String,
    /// Localized, human-readable message.
    #[schema(example = "User was not found")]
    pub message: String,
    /// The locale served, for client-side mismatch detection.
    #[schema(example = "en")]
    pub locale: String,
    /// Populated only for 422 validation failures.
    #[serde(skip_serializing_if = "Vec::is_empty", default)]
    pub fields: Vec<FieldError>,
    /// Populated only for 429 rate-limited responses.
    #[serde(skip_serializing_if = "Option::is_none")]
    #[schema(example = 12)]
    pub retry_after: Option<u64>,
}

/// The unified error kind. One variant per HTTP response class.
///
/// `AppError` wraps this with an optional request locale so that the
/// `ResponseError` impl can render localized messages.
#[derive(Debug, Clone)]
pub enum ErrorKind {
    NotFound { resource: String },
    Unauthorized { reason: AuthErrorReason },
    Forbidden,
    Conflict { resource: String },
    BadRequest { message: Option<String> },
    Validation { errors: Vec<FieldError> },
    RateLimited { retry_after: u64 },
    Internal,
}

/// More specific classification for 401 responses. Determines which Fluent
/// key is rendered.
#[derive(Debug, Clone, Copy)]
pub enum AuthErrorReason {
    Missing,
    InvalidCredentials,
    TokenInvalid,
    TokenExpired,
    RefreshReused,
}

/// Unified application error.
///
/// Construct via the associated functions ([`AppError::not_found`], etc.),
/// attach a locale with [`AppError::with_locale`] in handlers, and return via
/// `?`. Actix renders it via [`ResponseError`] using the globally registered
/// [`crate::i18n::I18n`] instance.
#[derive(Debug, Clone)]
pub struct AppError {
    kind: ErrorKind,
    locale: Option<LanguageIdentifier>,
}

impl AppError {
    pub fn new(kind: ErrorKind) -> Self {
        Self { kind, locale: None }
    }

    pub fn kind(&self) -> &ErrorKind {
        &self.kind
    }

    pub fn with_locale(mut self, locale: &LanguageIdentifier) -> Self {
        self.locale = Some(locale.clone());
        self
    }

    pub fn not_found(resource: impl Into<String>) -> Self {
        Self::new(ErrorKind::NotFound {
            resource: resource.into(),
        })
    }

    pub fn unauthorized(reason: AuthErrorReason) -> Self {
        Self::new(ErrorKind::Unauthorized { reason })
    }

    pub fn forbidden() -> Self {
        Self::new(ErrorKind::Forbidden)
    }

    pub fn conflict(resource: impl Into<String>) -> Self {
        Self::new(ErrorKind::Conflict {
            resource: resource.into(),
        })
    }

    pub fn bad_request(message: impl Into<String>) -> Self {
        Self::new(ErrorKind::BadRequest {
            message: Some(message.into()),
        })
    }

    pub fn validation(errors: Vec<FieldError>) -> Self {
        Self::new(ErrorKind::Validation { errors })
    }

    pub fn rate_limited(retry_after: u64) -> Self {
        Self::new(ErrorKind::RateLimited { retry_after })
    }

    pub fn internal() -> Self {
        Self::new(ErrorKind::Internal)
    }

    /// Stable English identifier. Safe for client-side switching; never changes
    /// across locales or releases. Logged in structured fields.
    pub fn code(&self) -> &'static str {
        match &self.kind {
            ErrorKind::NotFound { .. } => "not_found",
            ErrorKind::Unauthorized { .. } => "unauthorized",
            ErrorKind::Forbidden => "forbidden",
            ErrorKind::Conflict { .. } => "conflict",
            ErrorKind::BadRequest { .. } => "bad_request",
            ErrorKind::Validation { .. } => "validation_failed",
            ErrorKind::RateLimited { .. } => "rate_limited",
            ErrorKind::Internal => "internal",
        }
    }

    /// Fluent message key used to render the `message` field.
    pub fn fluent_key(&self) -> &'static str {
        match &self.kind {
            ErrorKind::NotFound { .. } => "error-not-found",
            ErrorKind::Unauthorized { reason } => match reason {
                AuthErrorReason::Missing => "error-unauthorized",
                AuthErrorReason::InvalidCredentials => "auth-invalid-credentials",
                AuthErrorReason::TokenInvalid => "auth-token-invalid",
                AuthErrorReason::TokenExpired => "auth-token-expired",
                AuthErrorReason::RefreshReused => "auth-refresh-reused",
            },
            ErrorKind::Forbidden => "error-forbidden",
            ErrorKind::Conflict { .. } => "error-conflict",
            ErrorKind::BadRequest { .. } => "error-bad-request",
            ErrorKind::Validation { .. } => "error-validation",
            ErrorKind::RateLimited { .. } => "error-rate-limited",
            ErrorKind::Internal => "error-internal",
        }
    }

    pub fn status_code(&self) -> StatusCode {
        match &self.kind {
            ErrorKind::NotFound { .. } => StatusCode::NOT_FOUND,
            ErrorKind::Unauthorized { .. } => StatusCode::UNAUTHORIZED,
            ErrorKind::Forbidden => StatusCode::FORBIDDEN,
            ErrorKind::Conflict { .. } => StatusCode::CONFLICT,
            ErrorKind::BadRequest { .. } => StatusCode::BAD_REQUEST,
            ErrorKind::Validation { .. } => StatusCode::UNPROCESSABLE_ENTITY,
            ErrorKind::RateLimited { .. } => StatusCode::TOO_MANY_REQUESTS,
            ErrorKind::Internal => StatusCode::INTERNAL_SERVER_ERROR,
        }
    }

    fn fluent_args(&self) -> Option<FluentArgs<'_>> {
        let mut args = FluentArgs::new();
        match &self.kind {
            ErrorKind::NotFound { resource } | ErrorKind::Conflict { resource } => {
                args.set("resource", FluentValue::from(resource.as_str()));
            }
            ErrorKind::RateLimited { retry_after } => {
                args.set("retry_after", FluentValue::from(*retry_after));
            }
            _ => return None,
        }
        Some(args)
    }

    fn render_message(&self, locale: &LanguageIdentifier) -> String {
        match try_i18n() {
            Some(i18n) => {
                let args = self.fluent_args();
                i18n.format(locale, self.fluent_key(), args.as_ref())
            }
            None => self.fluent_key().to_string(),
        }
    }

    fn resolved_locale(&self) -> LanguageIdentifier {
        self.locale.clone().unwrap_or_else(|| {
            try_i18n()
                .map(|i| i.default_locale().clone())
                .unwrap_or_else(|| "en".parse().expect("en is valid"))
        })
    }
}

impl std::fmt::Display for AppError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}: {}", self.code(), self.fluent_key())
    }
}

impl std::error::Error for AppError {}

#[derive(Debug, Serialize)]
struct WireErrorResponse<'a> {
    error: WireErrorBody<'a>,
}

#[derive(Debug, Serialize)]
struct WireErrorBody<'a> {
    code: &'a str,
    message: String,
    locale: String,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    fields: Vec<FieldError>,
    #[serde(skip_serializing_if = "Option::is_none")]
    retry_after: Option<u64>,
}

impl ResponseError for AppError {
    fn status_code(&self) -> StatusCode {
        AppError::status_code(self)
    }

    fn error_response(&self) -> HttpResponse {
        let locale = self.resolved_locale();
        let message = self.render_message(&locale);

        let fields: Vec<FieldError> = match &self.kind {
            ErrorKind::Validation { errors } => errors
                .iter()
                .map(|fe| {
                    let mut rendered = fe.clone();
                    if let Some(i18n) = try_i18n() {
                        let args = build_field_args(&fe.params);
                        rendered.message = Some(i18n.format(&locale, &fe.code, Some(&args)));
                    } else {
                        rendered.message = Some(fe.code.clone());
                    }
                    rendered
                })
                .collect(),
            _ => Vec::new(),
        };

        let retry_after = match &self.kind {
            ErrorKind::RateLimited { retry_after } => Some(*retry_after),
            _ => None,
        };

        let body = WireErrorResponse {
            error: WireErrorBody {
                code: self.code(),
                message,
                locale: locale.to_string(),
                fields,
                retry_after,
            },
        };

        let mut builder = HttpResponse::build(self.status_code());
        builder.insert_header(("Content-Language", locale.to_string()));
        if let Some(secs) = retry_after {
            builder.insert_header(("Retry-After", secs.to_string()));
        }
        builder.json(body)
    }
}

fn build_field_args(params: &serde_json::Map<String, serde_json::Value>) -> FluentArgs<'_> {
    let mut args = FluentArgs::new();
    for (k, v) in params {
        let value = match v {
            serde_json::Value::String(s) => FluentValue::from(s.as_str()),
            serde_json::Value::Number(n) => {
                if let Some(i) = n.as_i64() {
                    FluentValue::from(i)
                } else if let Some(f) = n.as_f64() {
                    FluentValue::from(f)
                } else {
                    FluentValue::from(n.to_string())
                }
            }
            other => FluentValue::from(other.to_string()),
        };
        args.set(k.clone(), value);
    }
    args
}
