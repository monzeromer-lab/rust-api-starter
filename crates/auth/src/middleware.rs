//! Request extractors that identify and authorize the caller.
//!
//! The canonical flow: add `AuthenticatedUser` as a handler argument on any
//! route that requires a valid JWT. Add `AdminOnly` on top for admin-only
//! routes.

use std::future::{ready, Ready};

use actix_web::{dev::Payload, web, FromRequest, HttpMessage, HttpRequest};
use common::{error::AuthErrorReason, AppError, RequestLocale};
use uuid::Uuid;

use crate::jwt::JwtService;
use crate::models::Role;

/// A user proven to hold a valid access token.
#[derive(Debug, Clone)]
pub struct AuthenticatedUser {
    pub id: Uuid,
    pub role: Role,
}

/// An authenticated user whose role is `admin`. Acts as a route guard: a
/// handler that takes this extractor is automatically 403-gated for
/// non-admins.
#[derive(Debug, Clone)]
pub struct AdminOnly(pub AuthenticatedUser);

impl FromRequest for AuthenticatedUser {
    type Error = AppError;
    type Future = Ready<Result<Self, Self::Error>>;

    fn from_request(req: &HttpRequest, _: &mut Payload) -> Self::Future {
        if let Some(cached) = req.extensions().get::<AuthenticatedUser>().cloned() {
            return ready(Ok(cached));
        }
        let locale = req
            .extensions()
            .get::<RequestLocale>()
            .cloned()
            .map(|l| l.0);
        let result = extract(req).map_err(|e| match locale {
            Some(l) => e.with_locale(&l),
            None => e,
        });
        if let Ok(user) = &result {
            req.extensions_mut().insert(user.clone());
        }
        ready(result)
    }
}

impl FromRequest for AdminOnly {
    type Error = AppError;
    type Future = Ready<Result<Self, Self::Error>>;

    fn from_request(req: &HttpRequest, payload: &mut Payload) -> Self::Future {
        let locale = req
            .extensions()
            .get::<RequestLocale>()
            .cloned()
            .map(|l| l.0);
        let user = match AuthenticatedUser::from_request(req, payload).into_inner() {
            Ok(u) => u,
            Err(e) => return ready(Err(e)),
        };
        if !matches!(user.role, Role::Admin) {
            let err = AppError::forbidden();
            let err = match locale {
                Some(l) => err.with_locale(&l),
                None => err,
            };
            return ready(Err(err));
        }
        ready(Ok(AdminOnly(user)))
    }
}

fn extract(req: &HttpRequest) -> Result<AuthenticatedUser, AppError> {
    let header = req
        .headers()
        .get(actix_web::http::header::AUTHORIZATION)
        .and_then(|h| h.to_str().ok())
        .ok_or_else(|| AppError::unauthorized(AuthErrorReason::Missing))?;
    let token = header
        .strip_prefix("Bearer ")
        .or_else(|| header.strip_prefix("bearer "))
        .ok_or_else(|| AppError::unauthorized(AuthErrorReason::Missing))?;

    let jwt = req
        .app_data::<web::Data<JwtService>>()
        .ok_or_else(|| {
            tracing::error!("JwtService not registered in app_data");
            AppError::internal()
        })?
        .clone();

    let (id, role) = jwt.authenticate(token)?;
    Ok(AuthenticatedUser {
        id,
        role: Role::from_db(&role),
    })
}
