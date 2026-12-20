//! Thin wrappers over browser APIs. They do nothing during server rendering, so
//! components can call them unconditionally.

/// Loads `path` with a full page load (used after login/logout so every part of the page
/// is rendered again for the new user).
pub fn hard_navigate(path: &str) {
    #[cfg(feature = "hydrate")]
    if let Some(w) = web_sys::window() {
        let _ = w.location().assign(path);
    }
    #[cfg(not(feature = "hydrate"))]
    let _ = path;
}

/// Reloads the current page.
pub fn reload() {
    #[cfg(feature = "hydrate")]
    if let Some(w) = web_sys::window() {
        let _ = w.location().reload();
    }
}

/// Asks the user to confirm; always `true` outside the browser.
pub fn confirm(message: &str) -> bool {
    #[cfg(feature = "hydrate")]
    {
        web_sys::window()
            .and_then(|w| w.confirm_with_message(message).ok())
            .unwrap_or(false)
    }
    #[cfg(not(feature = "hydrate"))]
    {
        let _ = message;
        true
    }
}

/// Opens the browser's print dialog.
pub fn print() {
    #[cfg(feature = "hydrate")]
    if let Some(w) = web_sys::window() {
        let _ = w.print();
    }
}

/// The site's host name as seen by the browser, e.g. `jonastoolbox.be`.
pub fn host() -> String {
    #[cfg(feature = "hydrate")]
    if let Some(host) = web_sys::window().and_then(|w| w.location().host().ok()) {
        return host;
    }
    "jonastoolbox.be".to_string()
}

/// The language the server rendered the page in (`<html lang>`), read during hydration.
pub fn document_lang() -> Option<jt_core::Lang> {
    #[cfg(feature = "hydrate")]
    {
        let lang = web_sys::window()?
            .document()?
            .document_element()?
            .get_attribute("lang")?;
        jt_core::Lang::from_code(&lang)
    }
    #[cfg(not(feature = "hydrate"))]
    None
}
