//! Verifies that the `/auth/register` endpoint returns 429 after bursting
//! past the configured rate limit from a single IP.

use integration_tests::{unique_email, TestApp};
use reqwest::StatusCode;

#[actix_web::test]
async fn register_returns_429_on_burst() {
    let app = TestApp::spawn().await;

    let mut statuses = Vec::new();
    for _ in 0..12 {
        let resp = app
            .client
            .post(app.url("/auth/register"))
            .json(&serde_json::json!({
                "email": unique_email(),
                "password": "strong-password-9",
            }))
            .send()
            .await
            .unwrap();
        statuses.push(resp.status());
    }

    assert!(
        statuses.contains(&StatusCode::TOO_MANY_REQUESTS),
        "expected at least one 429 response; got {statuses:?}"
    );
}
