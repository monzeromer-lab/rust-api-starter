use std::future::{ready, Ready};

use actix_web::{dev::Payload, FromRequest, HttpMessage, HttpRequest};
use unic_langid::LanguageIdentifier;

use super::bundle::try_i18n;

/// The locale resolved for the current request.
///
/// Inserted into request extensions by the i18n middleware in the `api` crate
/// and extracted here via `FromRequest`. If missing (e.g. tests without the
/// middleware), falls back to the configured default locale.
#[derive(Debug, Clone)]
pub struct RequestLocale(pub LanguageIdentifier);

impl RequestLocale {
    pub fn inner(&self) -> &LanguageIdentifier {
        &self.0
    }
}

impl FromRequest for RequestLocale {
    type Error = actix_web::Error;
    type Future = Ready<Result<Self, Self::Error>>;

    fn from_request(req: &HttpRequest, _: &mut Payload) -> Self::Future {
        if let Some(loc) = req.extensions().get::<RequestLocale>() {
            return ready(Ok(loc.clone()));
        }
        let fallback = try_i18n()
            .map(|i| i.default_locale().clone())
            .unwrap_or_else(|| "en".parse().expect("en is a valid language identifier"));
        ready(Ok(RequestLocale(fallback)))
    }
}

/// Pick the best supported locale for a client, given an `Accept-Language`
/// header value. Returns `default` if the header is absent, empty, or none of
/// its entries match a supported locale.
pub fn negotiate_locale(
    accept_language: Option<&str>,
    supported: &[LanguageIdentifier],
    default: &LanguageIdentifier,
) -> LanguageIdentifier {
    let Some(header) = accept_language else {
        return default.clone();
    };
    let header = header.trim();
    if header.is_empty() {
        return default.clone();
    }

    let ranked = accept_language::parse(header);
    for tag in ranked {
        if let Ok(candidate) = tag.parse::<LanguageIdentifier>() {
            if let Some(hit) = supported.iter().find(|l| matches_locale(l, &candidate)) {
                return hit.clone();
            }
        }
    }
    default.clone()
}

fn matches_locale(supported: &LanguageIdentifier, requested: &LanguageIdentifier) -> bool {
    supported.language == requested.language
        && (supported.region.is_none()
            || requested.region.is_none()
            || supported.region == requested.region)
}

#[cfg(test)]
mod tests {
    use super::*;
    use unic_langid::langid;

    #[test]
    fn negotiates_simple_match() {
        let supported = vec![langid!("en"), langid!("ar")];
        let default = langid!("en");
        assert_eq!(
            negotiate_locale(Some("ar"), &supported, &default),
            langid!("ar")
        );
    }

    #[test]
    fn falls_back_when_unsupported() {
        let supported = vec![langid!("en"), langid!("ar")];
        let default = langid!("en");
        assert_eq!(
            negotiate_locale(Some("fr"), &supported, &default),
            langid!("en")
        );
    }

    #[test]
    fn picks_highest_priority_supported() {
        let supported = vec![langid!("en"), langid!("ar")];
        let default = langid!("en");
        assert_eq!(
            negotiate_locale(Some("ar-SA,ar;q=0.9,en;q=0.8"), &supported, &default),
            langid!("ar")
        );
    }

    #[test]
    fn returns_default_on_missing_header() {
        let supported = vec![langid!("en"), langid!("ar")];
        let default = langid!("en");
        assert_eq!(negotiate_locale(None, &supported, &default), langid!("en"));
    }
}
