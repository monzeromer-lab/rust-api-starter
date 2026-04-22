//! Foundation crate for rust-api-starter.
//!
//! Provides the unified [`AppError`] type, internationalization infrastructure
//! built on Mozilla Fluent, locale negotiation from `Accept-Language`, and
//! validation helpers shared across all domain crates.

pub mod error;
pub mod i18n;
pub mod validation;

pub use error::{AppError, ErrorBody, ErrorKind, ErrorResponse, FieldError, Result};
pub use i18n::{i18n, init_i18n, negotiate_locale, I18n, RequestLocale};

/// Re-export of `fluent`'s argument type for convenient error-parameter construction.
pub use fluent::FluentArgs;
pub use fluent::FluentValue;
pub use unic_langid::{langid, LanguageIdentifier};
