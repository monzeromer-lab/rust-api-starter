//! Localized, IP-keyed rate limiting.
//!
//! Uses `governor` directly (not `actix-governor`) so we can:
//! 1. Return our own localized [`AppError::rate_limited`] response shape.
//! 2. Set `Retry-After` based on the configured window, with a localized message.
//! 3. Respect `X-Forwarded-For` only when the immediate peer is in the
//!    configured `trusted_proxies` list.
//!
//! Each [`LocalizedRateLimit`] owns a separate limiter, so wrapping different
//! routes produces independent token buckets (e.g. stricter on `/auth/register`,
//! looser on `/auth/login`).

use std::future::{ready, Ready};
use std::net::IpAddr;
use std::num::NonZeroU32;
use std::rc::Rc;
use std::str::FromStr;
use std::sync::Arc;

use actix_service::{Service, Transform};
use actix_web::{
    body::{BoxBody, EitherBody, MessageBody},
    dev::{ServiceRequest, ServiceResponse},
    Error, HttpMessage, HttpResponse,
};
use common::{AppError, RequestLocale};
use futures_util::future::LocalBoxFuture;
use governor::{
    clock::{Clock, DefaultClock},
    state::keyed::DefaultKeyedStateStore,
    Quota, RateLimiter,
};

/// Construct a [`LocalizedRateLimit`] configured for `requests_per_minute`
/// sustained with a `burst` allowance. `burst == 0` disables rate limiting.
pub fn build_governor(
    requests_per_minute: u32,
    burst: u32,
    trusted_proxies: Arc<Vec<IpAddr>>,
) -> LocalizedRateLimit {
    LocalizedRateLimit::new(requests_per_minute, burst, trusted_proxies)
}

type KeyedLimiter = RateLimiter<
    IpAddr,
    DefaultKeyedStateStore<IpAddr>,
    DefaultClock,
    governor::middleware::NoOpMiddleware,
>;

#[derive(Clone)]
pub struct LocalizedRateLimit {
    limiter: Option<Arc<KeyedLimiter>>,
    trusted_proxies: Arc<Vec<IpAddr>>,
    window_seconds: u64,
}

impl LocalizedRateLimit {
    pub fn new(requests_per_minute: u32, burst: u32, trusted_proxies: Arc<Vec<IpAddr>>) -> Self {
        let limiter = if burst == 0 || requests_per_minute == 0 {
            None
        } else {
            let rpm = NonZeroU32::new(requests_per_minute).unwrap();
            let burst_nz = NonZeroU32::new(burst).unwrap();
            let quota = Quota::per_minute(rpm).allow_burst(burst_nz);
            Some(Arc::new(RateLimiter::keyed(quota)))
        };
        Self {
            limiter,
            trusted_proxies,
            window_seconds: 60,
        }
    }
}

impl<S, B> Transform<S, ServiceRequest> for LocalizedRateLimit
where
    S: Service<ServiceRequest, Response = ServiceResponse<B>, Error = Error> + 'static,
    S::Future: 'static,
    B: MessageBody + 'static,
{
    type Response = ServiceResponse<EitherBody<B, BoxBody>>;
    type Error = Error;
    type InitError = ();
    type Transform = LocalizedRateLimitService<S>;
    type Future = Ready<Result<Self::Transform, Self::InitError>>;

    fn new_transform(&self, service: S) -> Self::Future {
        ready(Ok(LocalizedRateLimitService {
            service: Rc::new(service),
            limiter: self.limiter.clone(),
            trusted_proxies: self.trusted_proxies.clone(),
            window_seconds: self.window_seconds,
        }))
    }
}

pub struct LocalizedRateLimitService<S> {
    service: Rc<S>,
    limiter: Option<Arc<KeyedLimiter>>,
    trusted_proxies: Arc<Vec<IpAddr>>,
    window_seconds: u64,
}

impl<S, B> Service<ServiceRequest> for LocalizedRateLimitService<S>
where
    S: Service<ServiceRequest, Response = ServiceResponse<B>, Error = Error> + 'static,
    S::Future: 'static,
    B: MessageBody + 'static,
{
    type Response = ServiceResponse<EitherBody<B, BoxBody>>;
    type Error = Error;
    type Future = LocalBoxFuture<'static, Result<Self::Response, Self::Error>>;

    actix_service::forward_ready!(service);

    fn call(&self, req: ServiceRequest) -> Self::Future {
        let Some(limiter) = self.limiter.clone() else {
            let service = self.service.clone();
            return Box::pin(async move {
                let res = service.call(req).await?;
                Ok(res.map_into_left_body())
            });
        };

        let client_ip = extract_client_ip(&req, &self.trusted_proxies);
        let service = self.service.clone();
        let window_seconds = self.window_seconds;

        match limiter.check_key(&client_ip) {
            Ok(_) => Box::pin(async move {
                let res = service.call(req).await?;
                Ok(res.map_into_left_body())
            }),
            Err(not_until) => {
                let retry_after = not_until
                    .wait_time_from(DefaultClock::default().now())
                    .as_secs()
                    .max(1)
                    .min(window_seconds);
                let locale = req
                    .extensions()
                    .get::<RequestLocale>()
                    .cloned()
                    .map(|l| l.0);
                let mut err = AppError::rate_limited(retry_after);
                if let Some(l) = locale {
                    err = err.with_locale(&l);
                }
                let (http_req, _) = req.into_parts();
                let response: HttpResponse = actix_web::ResponseError::error_response(&err);
                Box::pin(async move {
                    Ok(ServiceResponse::new(http_req, response).map_into_right_body())
                })
            }
        }
    }
}

/// Extract the effective client IP, honouring `X-Forwarded-For` only when the
/// immediate peer is listed in `trusted_proxies`.
fn extract_client_ip(req: &ServiceRequest, trusted_proxies: &[IpAddr]) -> IpAddr {
    let peer = req
        .peer_addr()
        .map(|addr| addr.ip())
        .unwrap_or_else(|| IpAddr::from([127, 0, 0, 1]));

    if trusted_proxies.contains(&peer) {
        if let Some(xff) = req
            .headers()
            .get("x-forwarded-for")
            .and_then(|v| v.to_str().ok())
        {
            // Take the first (left-most) entry, which is the original client.
            if let Some(first) = xff.split(',').next() {
                if let Ok(ip) = IpAddr::from_str(first.trim()) {
                    return ip;
                }
            }
        }
    }
    peer
}
