#![warn(clippy::all)]
#![deny(clippy::unwrap_used)]

pub mod routing;

pub mod app;
pub mod components;
pub mod shell;

#[cfg(feature = "hydrate")]
#[wasm_bindgen::prelude::wasm_bindgen]
pub fn hydrate() {
    use app::App;
    // TODO: Initialize console logging with Debug level using console_log::init_with_level
    // TODO: Set panic hook using console_error_panic_hook::set_once for better error messages

    // TODO: Hydrate the App component into the body using leptos::mount::hydrate_body
    todo!();
}
