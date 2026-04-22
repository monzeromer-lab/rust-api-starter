//! Application-wide middleware: request ID, locale negotiation, security
//! headers, and localized rate limiting.

pub mod i18n;
pub mod rate_limit;
pub mod request_id;
pub mod security_headers;

pub use i18n::I18nMiddleware;
pub use rate_limit::{build_governor, LocalizedRateLimit};
pub use request_id::{RequestId, RequestIdMiddleware};
pub use security_headers::SecurityHeaders;
