use integration_tests::{unique_email, TestApp};
use reqwest::StatusCode;
use serde_json::Value;

#[actix_web::test]
async fn get_me_returns_current_user() {
    let app = TestApp::spawn().await;
    let email = unique_email();
    let tokens = app.register_and_login(&email, "strong-password-9").await;

    let resp = app
        .client
        .get(app.url("/users/me"))
        .bearer_auth(&tokens.access_token)
        .send()
        .await
        .unwrap();
    assert_eq!(resp.status(), StatusCode::OK);
    let body: Value = resp.json().await.unwrap();
    assert_eq!(body["email"], email);
    assert_eq!(body["role"], "user");
}

#[actix_web::test]
async fn patch_me_updates_display_name() {
    let app = TestApp::spawn().await;
    let email = unique_email();
    let tokens = app.register_and_login(&email, "strong-password-9").await;

    let resp = app
        .client
        .patch(app.url("/users/me"))
        .bearer_auth(&tokens.access_token)
        .json(&serde_json::json!({ "display_name": "Ahmad" }))
        .send()
        .await
        .unwrap();
    assert_eq!(resp.status(), StatusCode::OK);
    let body: Value = resp.json().await.unwrap();
    assert_eq!(body["display_name"], "Ahmad");
}

#[actix_web::test]
async fn delete_me_removes_account() {
    let app = TestApp::spawn().await;
    let email = unique_email();
    let tokens = app.register_and_login(&email, "strong-password-9").await;

    let del = app
        .client
        .delete(app.url("/users/me"))
        .bearer_auth(&tokens.access_token)
        .send()
        .await
        .unwrap();
    assert_eq!(del.status(), StatusCode::NO_CONTENT);

    // Subsequent access with cached access token finds no user; 404 when
    // hitting endpoints that resolve the user record.
    let after = app
        .client
        .get(app.url("/users/me"))
        .bearer_auth(&tokens.access_token)
        .send()
        .await
        .unwrap();
    assert_eq!(after.status(), StatusCode::NOT_FOUND);
}

#[actix_web::test]
async fn list_users_requires_admin() {
    let app = TestApp::spawn().await;
    let email = unique_email();
    let tokens = app.register_and_login(&email, "strong-password-9").await;

    let resp = app
        .client
        .get(app.url("/users"))
        .bearer_auth(&tokens.access_token)
        .send()
        .await
        .unwrap();
    assert_eq!(resp.status(), StatusCode::FORBIDDEN);
}

#[actix_web::test]
async fn list_users_works_for_admin() {
    let app = TestApp::spawn().await;

    let email = unique_email();
    app.register_and_login(&email, "strong-password-9").await;
    app.promote_to_admin(&email).await;

    // Re-login so the new role appears in the JWT.
    let login = app
        .client
        .post(app.url("/auth/login"))
        .json(&serde_json::json!({ "email": email, "password": "strong-password-9" }))
        .send()
        .await
        .expect("admin login");
    let body: Value = login.json().await.expect("admin body");
    let admin_token = body["access_token"].as_str().unwrap().to_string();

    let resp = app
        .client
        .get(app.url("/users"))
        .bearer_auth(&admin_token)
        .send()
        .await
        .unwrap();
    assert_eq!(resp.status(), StatusCode::OK);
    let body: Value = resp.json().await.unwrap();
    assert!(body["total"].as_i64().unwrap() >= 1);
}
