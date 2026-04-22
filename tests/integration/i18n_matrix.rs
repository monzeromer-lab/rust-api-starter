//! Exhaustive i18n coverage: every error code × every supported locale.
//!
//! Directly exercises the Fluent bundles (no HTTP needed) to verify that
//! every [`common::error`] code resolves to a real message, not the fallback
//! key literal. Prevents "missing translation" regressions in CI.

use common::i18n::{i18n, messages};
use integration_tests::ensure_i18n;
use unic_langid::{langid, LanguageIdentifier};

fn all_error_keys() -> &'static [&'static str] {
    &[
        messages::error::NOT_FOUND,
        messages::error::UNAUTHORIZED,
        messages::error::FORBIDDEN,
        messages::error::CONFLICT,
        messages::error::BAD_REQUEST,
        messages::error::RATE_LIMITED,
        messages::error::INTERNAL,
        messages::error::VALIDATION,
    ]
}

fn all_validation_keys() -> &'static [&'static str] {
    &[
        messages::validation::EMAIL_INVALID,
        messages::validation::EMAIL_REQUIRED,
        messages::validation::PASSWORD_TOO_SHORT,
        messages::validation::PASSWORD_WEAK,
        messages::validation::LENGTH_MIN,
        messages::validation::LENGTH_MAX,
        messages::validation::REQUIRED,
    ]
}

fn all_auth_keys() -> &'static [&'static str] {
    &[
        messages::auth::INVALID_CREDENTIALS,
        messages::auth::TOKEN_EXPIRED,
        messages::auth::TOKEN_INVALID,
        messages::auth::REFRESH_REUSED,
        messages::auth::EMAIL_ALREADY_REGISTERED,
        messages::auth::REGISTERED,
    ]
}

fn all_locales() -> Vec<LanguageIdentifier> {
    vec![langid!("en"), langid!("ar")]
}

#[test]
fn every_error_key_renders_in_every_locale() {
    ensure_i18n();
    let i18n = i18n();
    let mut missing: Vec<(String, String)> = Vec::new();
    for locale in all_locales() {
        for key in all_error_keys()
            .iter()
            .chain(all_validation_keys())
            .chain(all_auth_keys())
        {
            let msg = i18n.format(&locale, key, None);
            // If the bundle fell back to the key literal, `msg == key`.
            if msg == *key {
                missing.push((locale.to_string(), (*key).to_string()));
            }
        }
    }
    assert!(
        missing.is_empty(),
        "missing translations (locale, key): {missing:?}"
    );
}

#[test]
fn arabic_error_not_found_interpolates_resource() {
    ensure_i18n();
    let i18n = i18n();
    let mut args = fluent::FluentArgs::new();
    args.set("resource", fluent::FluentValue::from("User"));
    let msg = i18n.format(&langid!("ar"), messages::error::NOT_FOUND, Some(&args));
    assert!(msg.contains("User"), "expected User in output, got {msg}");
    assert!(
        msg.contains("غير موجود"),
        "expected Arabic phrase, got {msg}"
    );
}

#[test]
fn english_rate_limit_includes_retry_after() {
    ensure_i18n();
    let i18n = i18n();
    let mut args = fluent::FluentArgs::new();
    args.set("retry_after", fluent::FluentValue::from(12_i64));
    let msg = i18n.format(&langid!("en"), messages::error::RATE_LIMITED, Some(&args));
    assert!(msg.contains("12"), "retry_after not interpolated: {msg}");
}
