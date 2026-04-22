//! Liveness (`/health`) and readiness (`/ready`) probes.

use actix_web::{web, HttpResponse};
use db::PgPool;
use serde::Serialize;

#[derive(Serialize)]
struct Status {
    status: &'static str,
}

pub async fn liveness() -> HttpResponse {
    HttpResponse::Ok().json(Status { status: "ok" })
}

pub async fn readiness(pool: web::Data<PgPool>) -> HttpResponse {
    match sqlx::query!(r#"SELECT 1 AS "one!""#)
        .fetch_one(pool.as_ref())
        .await
    {
        Ok(_) => HttpResponse::Ok().json(Status { status: "ready" }),
        Err(e) => {
            tracing::warn!(error = %e, "readiness probe failed");
            HttpResponse::ServiceUnavailable().json(Status {
                status: "not_ready",
            })
        }
    }
}
