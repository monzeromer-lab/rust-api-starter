use integration_tests::{unique_email, TestApp};
use reqwest::StatusCode;
use serde_json::Value;

#[actix_web::test]
async fn register_login_access_refresh_access_flow() {
    let app = TestApp::spawn().await;
    let email = unique_email();
    let password = "correct-horse-battery-staple-9";

    let tokens = app.register_and_login(&email, password).await;

    // Protected endpoint with valid token
    let me = app
        .client
        .get(app.url("/users/me"))
        .bearer_auth(&tokens.access_token)
        .send()
        .await
        .unwrap();
    assert_eq!(me.status(), StatusCode::OK);
    let body: Value = me.json().await.unwrap();
    assert_eq!(body["email"], email);

    // Refresh
    let refresh = app
        .client
        .post(app.url("/auth/refresh"))
        .json(&serde_json::json!({ "refresh_token": tokens.refresh_token }))
        .send()
        .await
        .unwrap();
    assert_eq!(refresh.status(), StatusCode::OK);
    let refreshed: Value = refresh.json().await.unwrap();
    let new_access = refreshed["access_token"].as_str().unwrap();
    assert_ne!(new_access, tokens.access_token);

    let me_again = app
        .client
        .get(app.url("/users/me"))
        .bearer_auth(new_access)
        .send()
        .await
        .unwrap();
    assert_eq!(me_again.status(), StatusCode::OK);
}

#[actix_web::test]
async fn rejects_missing_bearer_token() {
    let app = TestApp::spawn().await;
    let resp = app.client.get(app.url("/users/me")).send().await.unwrap();
    assert_eq!(resp.status(), StatusCode::UNAUTHORIZED);
}

#[actix_web::test]
async fn rejects_bad_credentials_without_user_enumeration() {
    let app = TestApp::spawn().await;
    let email = unique_email();
    let password = "correct-horse-battery-staple-9";

    // Register successfully
    app.register_and_login(&email, password).await;

    // Wrong password: should be 401
    let bad = app
        .client
        .post(app.url("/auth/login"))
        .json(&serde_json::json!({ "email": email, "password": "nope-nope-nope-1" }))
        .send()
        .await
        .unwrap();
    assert_eq!(bad.status(), StatusCode::UNAUTHORIZED);

    // Unknown user: should also be 401 (same status to avoid enumeration)
    let unknown = app
        .client
        .post(app.url("/auth/login"))
        .json(&serde_json::json!({
            "email": unique_email(),
            "password": "something-1",
        }))
        .send()
        .await
        .unwrap();
    assert_eq!(unknown.status(), StatusCode::UNAUTHORIZED);
}

#[actix_web::test]
async fn rejects_refresh_token_reuse() {
    let app = TestApp::spawn().await;
    let email = unique_email();
    let password = "correct-horse-battery-staple-9";
    let tokens = app.register_and_login(&email, password).await;

    // First refresh: OK
    let r1 = app
        .client
        .post(app.url("/auth/refresh"))
        .json(&serde_json::json!({ "refresh_token": tokens.refresh_token }))
        .send()
        .await
        .unwrap();
    assert_eq!(r1.status(), StatusCode::OK);

    // Second refresh with the SAME (now used) token: 401
    let r2 = app
        .client
        .post(app.url("/auth/refresh"))
        .json(&serde_json::json!({ "refresh_token": tokens.refresh_token }))
        .send()
        .await
        .unwrap();
    assert_eq!(r2.status(), StatusCode::UNAUTHORIZED);
}

#[actix_web::test]
async fn password_validation_rejects_weak_password() {
    let app = TestApp::spawn().await;
    let resp = app
        .client
        .post(app.url("/auth/register"))
        .json(&serde_json::json!({
            "email": unique_email(),
            "password": "nodigitshere",
        }))
        .send()
        .await
        .unwrap();
    assert_eq!(resp.status(), StatusCode::UNPROCESSABLE_ENTITY);
}
