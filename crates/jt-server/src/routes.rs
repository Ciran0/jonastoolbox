//! The HTTP router: Leptos pages and server functions, plus a few plain routes.

use axum::body::Body;
use axum::extract::{Path, Request};
use axum::http::{HeaderMap, HeaderValue, Method, StatusCode, header};
use axum::middleware::{self, Next};
use axum::response::{IntoResponse, Response};
use axum::routing::get;
use axum::{Extension, Router};
use jt_app::{App, shell};
use jt_core::{ToolId, User, UserId};
use jt_services::{AppState, ServiceError, auth, now_unix, students, tools};
use leptos::config::LeptosOptions;
use leptos::prelude::provide_context;
use leptos_axum::{LeptosRoutes, generate_route_list};

/// Builds the complete router.
pub fn build_router(state: AppState, leptos_options: LeptosOptions) -> Router {
    let routes = generate_route_list(App);
    let context_state = state.clone();
    let fallback_state = state.clone();
    Router::new()
        .route("/health", get(health))
        .route("/export/student/{id}", get(export_student))
        .leptos_routes_with_context(
            &leptos_options,
            routes,
            move || provide_context(context_state.clone()),
            {
                let options = leptos_options.clone();
                move || shell(options.clone())
            },
        )
        // Static files, and the "page not found" page (which shows who is signed in).
        .fallback(leptos_axum::file_and_error_handler_with_context(
            move || provide_context(fallback_state.clone()),
            shell,
        ))
        .layer(middleware::from_fn(limit_body))
        .layer(middleware::from_fn(page_guard))
        .layer(middleware::from_fn(check_origin))
        .layer(middleware::from_fn(security_headers))
        .layer(Extension(state))
        .with_state(leptos_options)
}

/// `GET /health`: 200 when the database answers (used by Docker and the deploy jobs).
async fn health(Extension(state): Extension<AppState>) -> impl IntoResponse {
    match state.db.ping().await {
        Ok(()) => (StatusCode::OK, "ok"),
        Err(e) => {
            tracing::error!(error = %e, "health check failed");
            (StatusCode::SERVICE_UNAVAILABLE, "database unavailable")
        }
    }
}

/// `GET /export/student/{id}`: downloads everything stored about a student (teacher only).
async fn export_student(
    Extension(state): Extension<AppState>,
    Path(id): Path<i64>,
    headers: HeaderMap,
) -> Response {
    let result = async {
        let token = cookie(&headers, auth::SESSION_COOKIE).ok_or(ServiceError::Unauthenticated)?;
        let user = auth::current_user(&state, &token, now_unix())
            .await?
            .ok_or(ServiceError::Unauthenticated)?;
        let data = students::export_student(&state, &user, UserId(id), now_unix()).await?;
        Ok::<_, ServiceError>((
            data["username"].as_str().unwrap_or("eleve").to_string(),
            data,
        ))
    }
    .await;
    match result {
        Ok((username, data)) => (
            [
                (
                    header::CONTENT_TYPE,
                    "application/json; charset=utf-8".to_string(),
                ),
                (
                    header::CONTENT_DISPOSITION,
                    format!("attachment; filename=\"jonastoolbox-{username}.json\""),
                ),
            ],
            serde_json::to_string_pretty(&data).unwrap_or_default(),
        )
            .into_response(),
        Err(ServiceError::Unauthenticated) => StatusCode::UNAUTHORIZED.into_response(),
        Err(ServiceError::Forbidden | ServiceError::NotFound) => {
            StatusCode::NOT_FOUND.into_response()
        }
        Err(_) => StatusCode::INTERNAL_SERVER_ERROR.into_response(),
    }
}

/// Reads one cookie from the request headers.
fn cookie(headers: &HeaderMap, name: &str) -> Option<String> {
    headers
        .get_all(header::COOKIE)
        .iter()
        .filter_map(|v| v.to_str().ok())
        .flat_map(|h| h.split(';'))
        .filter_map(|pair| pair.trim().split_once('='))
        .find(|(n, _)| *n == name)
        .map(|(_, v)| v.to_string())
}

/// CSRF protection: a state-changing request (anything but GET/HEAD) that carries an
/// `Origin` header must come from this site. Browsers always send `Origin` on cross-site
/// POSTs, so a form on another site cannot act with the user's session.
async fn check_origin(req: Request, next: Next) -> Response {
    if !matches!(*req.method(), Method::GET | Method::HEAD)
        && let Some(origin) = req.headers().get(header::ORIGIN)
    {
        let host = req
            .headers()
            .get(header::HOST)
            .and_then(|h| h.to_str().ok());
        let origin_host = origin
            .to_str()
            .ok()
            .and_then(|o| o.split_once("://"))
            .map(|(_, rest)| rest);
        if host.is_none() || origin_host != host {
            tracing::warn!(?origin, ?host, "cross-origin request refused");
            return (StatusCode::FORBIDDEN, "cross-origin request refused").into_response();
        }
    }
    next.run(req).await
}

/// Largest request body accepted. The biggest honest one (a 200-part circuit) is about 40 kB.
const MAX_BODY: usize = 256 * 1024;

/// Refuses oversized requests: server functions read the whole body into memory.
async fn limit_body(req: Request, next: Next) -> Response {
    if matches!(*req.method(), Method::GET | Method::HEAD) {
        return next.run(req).await;
    }
    let (parts, body) = req.into_parts();
    match axum::body::to_bytes(body, MAX_BODY).await {
        Ok(bytes) => {
            next.run(Request::from_parts(parts, Body::from(bytes)))
                .await
        }
        Err(_) => (StatusCode::PAYLOAD_TOO_LARGE, "request too large").into_response(),
    }
}

/// What the page guard decides for a page request.
#[derive(Debug, PartialEq, Eq)]
pub enum PageDecision {
    /// Render the page.
    Allow,
    /// Send the browser elsewhere.
    Redirect(&'static str),
}

/// Requests the page guard does not look at: server functions, assets, plain routes.
fn is_page_path(path: &str) -> bool {
    let exempt = ["/api/", "/pkg/", "/export/", "/health"];
    let is_file = path
        .rsplit('/')
        .next()
        .is_some_and(|last| last.contains('.'));
    !exempt.iter().any(|p| path.starts_with(p)) && !is_file
}

/// Where a user lands by default.
fn home_for(user: &User) -> &'static str {
    if user.is_teacher() { "/teacher" } else { "/" }
}

/// Decides whether a page may be shown. Pure, so it is unit-tested below.
///
/// `tool_allowed` is the result of the tool access check for `/t/<id>` pages.
/// This guard only shapes navigation; server functions enforce permissions on their own.
pub fn page_decision(path: &str, user: Option<&User>, tool_allowed: Option<bool>) -> PageDecision {
    use PageDecision::{Allow, Redirect};
    let Some(user) = user else {
        return if path == "/login" {
            Allow
        } else {
            Redirect("/login")
        };
    };
    if path == "/login" {
        return Redirect(home_for(user));
    }
    if user.must_change_password && path != "/password" {
        return Redirect("/password");
    }
    if (path == "/teacher" || path.starts_with("/teacher/")) && !user.is_teacher() {
        return Redirect("/");
    }
    if tool_allowed == Some(false) {
        return Redirect("/");
    }
    Allow
}

/// Applies [`page_decision`] to every GET of a page.
async fn page_guard(req: Request, next: Next) -> Response {
    let path = req.uri().path().to_string();
    if req.method() != Method::GET || !is_page_path(&path) {
        return next.run(req).await;
    }
    let Some(state) = req.extensions().get::<AppState>().cloned() else {
        return next.run(req).await;
    };
    let now = now_unix();
    let user = match cookie(req.headers(), auth::SESSION_COOKIE) {
        Some(token) => auth::current_user(&state, &token, now).await.ok().flatten(),
        None => None,
    };
    let tool_allowed = match (path.strip_prefix("/t/"), &user) {
        (Some(id), Some(u)) => match ToolId::new(id.trim_end_matches('/')) {
            Ok(tool) => Some(tools::require_tool_access(&state, u, &tool).await.is_ok()),
            Err(_) => None, // unknown id: the page shows "not found"
        },
        _ => None,
    };
    match page_decision(&path, user.as_ref(), tool_allowed) {
        PageDecision::Allow => next.run(req).await,
        PageDecision::Redirect(to) => {
            (StatusCode::SEE_OTHER, [(header::LOCATION, to)]).into_response()
        }
    }
}

/// Adds defensive HTTP headers to every response.
async fn security_headers(req: Request<Body>, next: Next) -> Response {
    let is_asset = {
        let path = req.uri().path();
        path.starts_with("/pkg/") || path == "/favicon.svg" || path == "/robots.txt"
    };
    let mut res = next.run(req).await;
    let h = res.headers_mut();
    if !is_asset {
        // Pages and data are personal: after signing out, "back" must not show them again.
        h.insert(header::CACHE_CONTROL, HeaderValue::from_static("no-store"));
    }
    // Pages bring their own policy, with a nonce (jt_app::shell); nothing else needs scripts.
    h.entry(header::CONTENT_SECURITY_POLICY)
        .or_insert(HeaderValue::from_static(
            "default-src 'none'; frame-ancestors 'none'",
        ));
    h.insert(
        "x-content-type-options",
        HeaderValue::from_static("nosniff"),
    );
    h.insert("x-frame-options", HeaderValue::from_static("DENY"));
    h.insert("referrer-policy", HeaderValue::from_static("same-origin"));
    h.insert(
        "permissions-policy",
        HeaderValue::from_static("camera=(), microphone=(), geolocation=()"),
    );
    res
}

#[cfg(test)]
mod tests {
    use super::*;
    use jt_core::Role;

    fn user(role: Role, must_change: bool) -> User {
        User {
            id: UserId(1),
            username: "u".into(),
            display_name: "U".into(),
            role,
            must_change_password: must_change,
            is_active: true,
            last_login_at: None,
        }
    }

    #[test]
    fn page_guard_decisions() {
        use PageDecision::{Allow, Redirect};
        let student = user(Role::Student, false);
        let teacher = user(Role::Teacher, false);
        let fresh = user(Role::Student, true);

        assert_eq!(page_decision("/", None, None), Redirect("/login"));
        assert_eq!(page_decision("/login", None, None), Allow);
        assert_eq!(
            page_decision("/login", Some(&teacher), None),
            Redirect("/teacher")
        );
        assert_eq!(page_decision("/login", Some(&student), None), Redirect("/"));
        assert_eq!(
            page_decision("/", Some(&fresh), None),
            Redirect("/password")
        );
        assert_eq!(page_decision("/password", Some(&fresh), None), Allow);
        assert_eq!(
            page_decision("/teacher/classes/1", Some(&student), None),
            Redirect("/")
        );
        assert_eq!(page_decision("/teacher", Some(&teacher), None), Allow);
        assert_eq!(
            page_decision("/t/example", Some(&student), Some(false)),
            Redirect("/")
        );
        assert_eq!(
            page_decision("/t/example", Some(&student), Some(true)),
            Allow
        );
    }

    #[test]
    fn assets_and_api_are_not_pages() {
        for p in [
            "/api/login123",
            "/pkg/jonastoolbox.wasm",
            "/favicon.svg",
            "/health",
            "/export/student/1",
        ] {
            assert!(!is_page_path(p), "{p}");
        }
        for p in ["/", "/teacher", "/t/example", "/login"] {
            assert!(is_page_path(p), "{p}");
        }
    }

    #[test]
    fn reads_cookies() {
        let mut headers = HeaderMap::new();
        headers.insert(
            header::COOKIE,
            HeaderValue::from_static("a=1; jt_session=abc"),
        );
        assert_eq!(cookie(&headers, "jt_session").as_deref(), Some("abc"));
        assert_eq!(cookie(&headers, "b"), None);
    }
}
