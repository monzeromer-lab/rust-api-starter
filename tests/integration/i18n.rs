use integration_tests::{unique_email, TestApp};
use reqwest::StatusCode;
use serde_json::Value;

async fn trigger_404_with_accept_language(
    app: &TestApp,
    accept: Option<&str>,
) -> (StatusCode, String, Value) {
    // Hitting a non-existent user with a valid admin token produces a localized 404.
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

    let random_id = uuid::Uuid::new_v4();
    let mut req = app
        .client
        .get(app.url(&format!("/users/{random_id}")))
        .bearer_auth(&admin_token);
    if let Some(v) = accept {
        req = req.header("Accept-Language", v);
    }
    let resp = req.send().await.expect("request");
    let status = resp.status();
    let content_language = resp
        .headers()
        .get("content-language")
        .and_then(|v| v.to_str().ok())
        .unwrap_or("")
        .to_string();
    let body: Value = resp.json().await.expect("body");
    (status, content_language, body)
}

#[actix_web::test]
async fn english_is_default_without_accept_language() {
    let app = TestApp::spawn().await;
    let (status, content_language, body) = trigger_404_with_accept_language(&app, None).await;
    assert_eq!(status, StatusCode::NOT_FOUND);
    assert_eq!(content_language, "en");
    assert_eq!(body["error"]["locale"], "en");
    assert!(body["error"]["message"]
        .as_str()
        .unwrap()
        .contains("not found"));
}

#[actix_web::test]
async fn arabic_is_served_when_requested() {
    let app = TestApp::spawn().await;
    let (status, content_language, body) = trigger_404_with_accept_language(&app, Some("ar")).await;
    assert_eq!(status, StatusCode::NOT_FOUND);
    assert_eq!(content_language, "ar");
    assert_eq!(body["error"]["locale"], "ar");
    let msg = body["error"]["message"].as_str().unwrap();
    assert!(
        msg.contains("غير موجود"),
        "expected Arabic message, got {msg}"
    );
}

#[actix_web::test]
async fn unsupported_language_falls_back_to_english() {
    let app = TestApp::spawn().await;
    let (_, content_language, body) = trigger_404_with_accept_language(&app, Some("fr")).await;
    assert_eq!(content_language, "en");
    assert_eq!(body["error"]["locale"], "en");
}

#[actix_web::test]
async fn prioritized_accept_language_picks_arabic() {
    let app = TestApp::spawn().await;
    let (_, content_language, body) =
        trigger_404_with_accept_language(&app, Some("ar-SA,ar;q=0.9,en;q=0.8")).await;
    assert_eq!(content_language, "ar");
    assert_eq!(body["error"]["locale"], "ar");
}
