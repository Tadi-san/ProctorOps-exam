mod common;

use rocket::http::Status;

use common::{
    auth_headers, login, setup_app, ADMIN_PASSWORD, ADMIN_USERNAME,
};

#[rocket::async_test]
async fn login_success_returns_tokens() {
    let app = setup_app().await.expect("Failed to initialize test app");

    let (status, body) = login(&app.client, ADMIN_USERNAME, ADMIN_PASSWORD).await;
    assert_eq!(status, Status::Ok);

    let body = body.expect("json body");
    assert!(body["jwt"].as_str().is_some());
    assert!(body["session_id"].as_str().is_some());
    assert!(body["jwt_expires_at"].as_str().is_some());
    assert!(body["session_expires_at"].as_str().is_some());
}

#[rocket::async_test]
async fn login_failure_wrong_password_returns_401() {
    let app = setup_app().await.expect("Failed to initialize test app");

    let (status, body) = login(&app.client, ADMIN_USERNAME, "WrongPass#2026!").await;
    assert_eq!(status, Status::Unauthorized);

    let body = body.expect("json body");
    assert_eq!(body["code"].as_u64(), Some(401));
}

#[rocket::async_test]
async fn login_lockout_after_5_failed_attempts() {
    let app = setup_app().await.expect("Failed to initialize test app");

    for _ in 0..5 {
        let (status, _) = login(&app.client, ADMIN_USERNAME, "WrongPass#2026!").await;
        assert_eq!(status, Status::Unauthorized);
    }

    let (status, _) = login(&app.client, ADMIN_USERNAME, ADMIN_PASSWORD).await;
    assert_eq!(status, Status::Unauthorized);
}

#[rocket::async_test]
async fn protected_without_token_returns_401() {
    let app = setup_app().await.expect("Failed to initialize test app");

    let response = app.client.get("/api/v1/candidates").dispatch().await;
    assert_eq!(response.status(), Status::Unauthorized);
}

#[rocket::async_test]
async fn protected_with_invalid_token_returns_401() {
    let app = setup_app().await.expect("Failed to initialize test app");

    let response = app
        .client
        .get("/api/v1/candidates")
        .header(rocket::http::Header::new("Authorization", "Bearer not-a-real-token"))
        .header(rocket::http::Header::new("x-session-id", "bad-session"))
        .dispatch()
        .await;

    assert_eq!(response.status(), Status::Unauthorized);
}

#[rocket::async_test]
async fn token_can_access_protected_route() {
    let app = setup_app().await.expect("Failed to initialize test app");

    let (status, body) = login(&app.client, ADMIN_USERNAME, ADMIN_PASSWORD).await;
    assert_eq!(status, Status::Ok);
    let body = body.expect("json");
    let headers = auth_headers(&body);

    let response = common::attach_auth(app.client.get("/api/v1/candidates"), &headers)
        .dispatch()
        .await;
    assert_eq!(response.status(), Status::Ok);
}

#[rocket::async_test]
async fn jwt_only_can_access_protected_route() {
    let app = setup_app().await.expect("Failed to initialize test app");

    let (status, body) = login(&app.client, ADMIN_USERNAME, ADMIN_PASSWORD).await;
    assert_eq!(status, Status::Ok);
    let body = body.expect("json");
    let jwt = body["jwt"].as_str().expect("jwt");

    let response = app
        .client
        .get("/api/v1/candidates")
        .header(rocket::http::Header::new("Authorization", format!("Bearer {jwt}")))
        .dispatch()
        .await;
    assert_eq!(response.status(), Status::Ok);
}

#[rocket::async_test]
async fn session_only_can_access_protected_route() {
    let app = setup_app().await.expect("Failed to initialize test app");

    let (status, body) = login(&app.client, ADMIN_USERNAME, ADMIN_PASSWORD).await;
    assert_eq!(status, Status::Ok);
    let body = body.expect("json");
    let session_id = body["session_id"].as_str().expect("session").to_string();

    let response = app
        .client
        .get("/api/v1/candidates")
        .header(rocket::http::Header::new("x-session-id", session_id))
        .dispatch()
        .await;
    assert_eq!(response.status(), Status::Ok);
}

