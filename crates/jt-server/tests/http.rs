//! HTTP-level tests of the router: plain routes, CSRF origin check, security headers,
//! and a login round trip through the real server function endpoint.
#![allow(missing_docs, clippy::unwrap_used)]

use axum::body::{Body, to_bytes};
use axum::http::{Request, StatusCode, header};
use jt_server::build_router;
use jt_services::{AppState, auth, now_unix};
use leptos::config::LeptosOptions;
use tower::ServiceExt;

async fn app() -> (axum::Router, AppState) {
    let state = AppState::for_tests().await;
    let options = LeptosOptions::builder().output_name("jonastoolbox").build();
    (build_router(state.clone(), options), state)
}

#[tokio::test]
async fn health_answers_ok_with_security_headers() {
    let (app, _) = app().await;
    let res = app
        .oneshot(Request::get("/health").body(Body::empty()).unwrap())
        .await
        .unwrap();
    assert_eq!(res.status(), StatusCode::OK);
    assert_eq!(res.headers()["x-content-type-options"], "nosniff");
    assert_eq!(res.headers()["x-frame-options"], "DENY");
}

#[tokio::test]
async fn cross_origin_posts_are_refused() {
    let (app, _) = app().await;
    let req = Request::post("/api/login")
        .header(header::HOST, "jonastoolbox.be")
        .header(header::ORIGIN, "https://evil.example")
        .header(header::CONTENT_TYPE, "application/x-www-form-urlencoded")
        .body(Body::from("username=a&password=b"))
        .unwrap();
    assert_eq!(
        app.oneshot(req).await.unwrap().status(),
        StatusCode::FORBIDDEN
    );
}

/// Finds the URL of the `login` server function (Leptos appends a hash to the name).
fn login_path() -> String {
    leptos::server_fn::axum::server_fn_paths()
        .map(|(path, _)| path.to_string())
        .find(|p| p.starts_with("/api/login"))
        .expect("login server function registered")
}

#[tokio::test]
async fn login_sets_an_http_only_session_cookie() {
    let (app, state) = app().await;
    auth::create_teacher(&state, "jonas", "Jonas G.", "teacher-password", now_unix())
        .await
        .unwrap();

    let req = Request::post(login_path())
        .header(header::HOST, "jonastoolbox.be")
        .header(header::ORIGIN, "https://jonastoolbox.be")
        .header(header::CONTENT_TYPE, "application/x-www-form-urlencoded")
        .body(Body::from("username=jonas&password=teacher-password"))
        .unwrap();
    let res = app.clone().oneshot(req).await.unwrap();
    assert_eq!(res.status(), StatusCode::OK);
    let cookie = res.headers()[header::SET_COOKIE]
        .to_str()
        .unwrap()
        .to_string();
    assert!(
        cookie.starts_with("jt_session=")
            && cookie.contains("HttpOnly")
            && cookie.contains("SameSite=Lax")
            && !cookie.contains("Max-Age"),
        "{cookie}"
    );
    let body = to_bytes(res.into_body(), 1024).await.unwrap();
    assert_eq!(&body[..], b"\"/teacher\"");

    // Wrong password: an error, and no cookie.
    let req = Request::post(login_path())
        .header(header::CONTENT_TYPE, "application/x-www-form-urlencoded")
        .body(Body::from("username=jonas&password=wrong"))
        .unwrap();
    let res = app.oneshot(req).await.unwrap();
    assert!(!res.status().is_success());
    assert!(res.headers().get(header::SET_COOKIE).is_none());
}

#[tokio::test]
async fn anonymous_page_requests_go_to_login() {
    let (app, _) = app().await;
    let res = app
        .oneshot(Request::get("/teacher").body(Body::empty()).unwrap())
        .await
        .unwrap();
    assert_eq!(res.status(), StatusCode::SEE_OTHER);
    assert_eq!(res.headers()[header::LOCATION], "/login");
}

#[tokio::test]
async fn export_requires_a_teacher_session() {
    let (app, state) = app().await;
    let res = app
        .clone()
        .oneshot(
            Request::get("/export/student/1")
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(res.status(), StatusCode::UNAUTHORIZED);

    auth::create_teacher(&state, "jonas", "Jonas G.", "teacher-password", now_unix())
        .await
        .unwrap();
    let session = auth::login(&state, "jonas", "teacher-password", "t", now_unix())
        .await
        .unwrap();
    let req = Request::get("/export/student/999")
        .header(header::COOKIE, format!("jt_session={}", session.token))
        .body(Body::empty())
        .unwrap();
    assert_eq!(
        app.oneshot(req).await.unwrap().status(),
        StatusCode::NOT_FOUND
    );
}

/// The URL of a server function, by name.
fn api_path(name: &str) -> String {
    let prefix = format!("/api/{name}");
    leptos::server_fn::axum::server_fn_paths()
        .map(|(path, _)| path.to_string())
        .find(|p| p.starts_with(&prefix))
        .expect("server function registered")
}

#[tokio::test]
async fn oversized_requests_are_refused() {
    let (app, _) = app().await;
    let req = Request::post(login_path())
        .header(header::CONTENT_TYPE, "application/x-www-form-urlencoded")
        .body(Body::from("x".repeat(300 * 1024)))
        .unwrap();
    assert_eq!(
        app.oneshot(req).await.unwrap().status(),
        StatusCode::PAYLOAD_TOO_LARGE
    );
}

#[tokio::test]
async fn pages_allow_only_their_own_scripts_and_are_not_cached() {
    let (app, _) = app().await;
    let res = app
        .oneshot(Request::get("/login").body(Body::empty()).unwrap())
        .await
        .unwrap();
    assert_eq!(res.headers()[header::CACHE_CONTROL], "no-store");
    let csp = res.headers()[header::CONTENT_SECURITY_POLICY]
        .to_str()
        .unwrap()
        .to_string();
    let nonce = csp
        .split("'nonce-")
        .nth(1)
        .and_then(|rest| rest.split('\'').next())
        .expect("nonce in the policy")
        .to_string();
    let body = to_bytes(res.into_body(), 1 << 20).await.unwrap();
    let html = String::from_utf8_lossy(&body);
    for script in html.split("<script").skip(1) {
        let tag = script.split('>').next().unwrap();
        assert!(tag.contains(&nonce), "script without nonce: {tag}");
    }
}

#[tokio::test]
async fn a_first_password_opens_nothing_until_it_is_changed() {
    let (app, state) = app().await;
    let id = auth::create_teacher(&state, "jonas", "Jonas G.", "teacher-password", now_unix())
        .await
        .unwrap();
    let teacher = jt_db::users::get(&state.db, id).await.unwrap();
    let class = jt_services::classes::create_class(&state, &teacher, "2B", "2026-2027", now_unix())
        .await
        .unwrap();
    let creds =
        jt_services::students::add_students(&state, &teacher, class, "Léa Dupont", now_unix())
            .await
            .unwrap()
            .remove(0);
    let session = auth::login(&state, &creds.username, &creds.password, "t", now_unix())
        .await
        .unwrap();
    let call = |path: String, body: String| {
        let req = Request::post(path)
            .header(header::COOKIE, format!("jt_session={}", session.token))
            .header(header::CONTENT_TYPE, "application/x-www-form-urlencoded")
            .body(Body::from(body))
            .unwrap();
        app.clone().oneshot(req)
    };
    let res = call(api_path("my_tools"), "lang=Fr".into()).await.unwrap();
    assert!(!res.status().is_success());
    let change = format!(
        "current={}&new=my-new-password&confirm=my-new-password",
        creds.password
    );
    let res = call(api_path("change_password"), change).await.unwrap();
    assert_eq!(res.status(), StatusCode::OK);
    let res = call(api_path("my_tools"), "lang=Fr".into()).await.unwrap();
    assert_eq!(res.status(), StatusCode::OK);
}
