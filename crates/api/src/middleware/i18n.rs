//! i18n middleware: parses `Accept-Language`, resolves to a supported locale,
//! attaches [`RequestLocale`] to the request extensions, and sets the
//! `Content-Language` header on outgoing responses.

use std::future::{ready, Ready};
use std::sync::Arc;

use actix_service::{Service, Transform};
use actix_web::{
    body::MessageBody,
    dev::{ServiceRequest, ServiceResponse},
    http::header,
    Error, HttpMessage,
};
use common::{negotiate_locale, RequestLocale};
use futures_util::future::LocalBoxFuture;
use unic_langid::LanguageIdentifier;

#[derive(Clone)]
pub struct I18nMiddleware {
    inner: Arc<I18nConfig>,
}

struct I18nConfig {
    supported: Vec<LanguageIdentifier>,
    default: LanguageIdentifier,
}

impl I18nMiddleware {
    pub fn new(supported: Vec<LanguageIdentifier>, default: LanguageIdentifier) -> Self {
        Self {
            inner: Arc::new(I18nConfig { supported, default }),
        }
    }
}

impl<S, B> Transform<S, ServiceRequest> for I18nMiddleware
where
    S: Service<ServiceRequest, Response = ServiceResponse<B>, Error = Error> + 'static,
    S::Future: 'static,
    B: MessageBody + 'static,
{
    type Response = ServiceResponse<B>;
    type Error = Error;
    type InitError = ();
    type Transform = I18nMiddlewareService<S>;
    type Future = Ready<Result<Self::Transform, Self::InitError>>;

    fn new_transform(&self, service: S) -> Self::Future {
        ready(Ok(I18nMiddlewareService {
            service: Arc::new(service),
            config: self.inner.clone(),
        }))
    }
}

pub struct I18nMiddlewareService<S> {
    service: Arc<S>,
    config: Arc<I18nConfig>,
}

impl<S, B> Service<ServiceRequest> for I18nMiddlewareService<S>
where
    S: Service<ServiceRequest, Response = ServiceResponse<B>, Error = Error> + 'static,
    S::Future: 'static,
    B: MessageBody + 'static,
{
    type Response = ServiceResponse<B>;
    type Error = Error;
    type Future = LocalBoxFuture<'static, Result<Self::Response, Self::Error>>;

    actix_service::forward_ready!(service);

    fn call(&self, req: ServiceRequest) -> Self::Future {
        let cfg = self.config.clone();
        let service = self.service.clone();

        let accept = req
            .headers()
            .get(header::ACCEPT_LANGUAGE)
            .and_then(|v| v.to_str().ok())
            .map(|s| s.to_string());
        let locale = negotiate_locale(accept.as_deref(), &cfg.supported, &cfg.default);
        req.extensions_mut().insert(RequestLocale(locale.clone()));

        Box::pin(async move {
            let mut res = service.call(req).await?;
            if !res.headers().contains_key(header::CONTENT_LANGUAGE) {
                if let Ok(val) = header::HeaderValue::from_str(&locale.to_string()) {
                    res.headers_mut().insert(header::CONTENT_LANGUAGE, val);
                }
            }
            Ok(res)
        })
    }
}
