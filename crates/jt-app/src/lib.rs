//! The JonasToolbox Leptos application.
//!
//! This crate is compiled twice by cargo-leptos: with `ssr` into the server (rendering
//! HTML, running server functions) and with `hydrate` into the browser bundle (making the
//! page interactive). See `docs/src/architecture.md`.
//!
//! - [`App`] is the root component: language, session, header and routes.
//! - [`api`] holds the shell's server functions.
//! - [`pages`] holds one module per page; [`components`] the shared pieces.
//! - [`tools::registry`] lists the tools.

pub mod api;
pub mod browser;
pub mod components;
pub mod i18n;
pub mod pages;
pub mod tools;

use api::{SessionInfo, get_session};
use jt_core::Lang;
use jt_tool_api::AppError;
use leptos::prelude::*;
use leptos_meta::{MetaTags, Stylesheet, Title, provide_meta_context};
use leptos_router::components::{Route, Router, Routes};
use leptos_router::path;

/// The session resource shared through context by the root component.
pub type SessionResource = Resource<Result<SessionInfo, AppError>>;

/// The HTML document around the app (server side only).
pub fn shell(options: LeptosOptions) -> impl IntoView {
    let lang = initial_lang();
    view! {
        <!DOCTYPE html>
        <html lang=lang.code()>
            <head>
                <meta charset="utf-8"/>
                <meta name="viewport" content="width=device-width, initial-scale=1"/>
                <link rel="icon" href="/favicon.svg" type="image/svg+xml"/>
                <AutoReload options=options.clone()/>
                <HydrationScripts options/>
                <MetaTags/>
            </head>
            <body>
                <App/>
            </body>
        </html>
    }
}

/// The UI language for this render: the `jt_lang` cookie on the server, the `<html lang>`
/// attribute rendered by the server when hydrating, French otherwise.
fn initial_lang() -> Lang {
    #[cfg(feature = "ssr")]
    {
        jt_tool_api::server::request_cookie(jt_core::lang::LANG_COOKIE)
            .and_then(|c| Lang::from_code(&c))
            .unwrap_or_default()
    }
    #[cfg(not(feature = "ssr"))]
    {
        browser::document_lang().unwrap_or_default()
    }
}

/// The root component.
#[component]
pub fn App() -> impl IntoView {
    provide_meta_context();
    provide_context(initial_lang());
    let session: SessionResource = Resource::new(|| (), |_| get_session());
    provide_context(session);

    view! {
        <Stylesheet id="leptos" href="/pkg/jonastoolbox.css"/>
        <Title text="JonasToolbox"/>
        <Router>
            <components::layout::Header/>
            <main class="main">
                <Routes fallback=pages::not_found::NotFound>
                    <Route path=path!("/login") view=pages::login::LoginPage/>
                    <Route path=path!("/password") view=pages::password::PasswordPage/>
                    <Route path=path!("/") view=pages::home::HomePage/>
                    <Route path=path!("/t/:tool") view=pages::tool::ToolPage/>
                    <Route path=path!("/teacher") view=pages::teacher::DashboardPage/>
                    <Route path=path!("/teacher/classes/:id") view=pages::class::ClassPage/>
                    <Route path=path!("/teacher/classes/:id/t/:tool") view=pages::tool::TeacherToolPage/>
                </Routes>
            </main>
        </Router>
    }
}
