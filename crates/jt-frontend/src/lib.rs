//! Browser entry point of JonasToolbox.
//!
//! cargo-leptos compiles this crate to WebAssembly. When the page loads, the generated
//! JavaScript calls [`hydrate`], which attaches the Leptos app to the HTML already
//! rendered by the server. On native targets this crate is empty (see its Cargo.toml).

/// Makes the server-rendered page interactive.
#[cfg(target_arch = "wasm32")]
#[wasm_bindgen::prelude::wasm_bindgen]
pub fn hydrate() {
    console_error_panic_hook::set_once();
    leptos::mount::hydrate_body(jt_app::App);
}
