use leptos::prelude::*;

mod derived_signals;

use derived_signals::DerivedSignals;

// 💁 Run `trunk serve --open` to launch the app 🚀

pub fn main() {
    _ = console_log::init_with_level(log::Level::Debug);
    console_error_panic_hook::set_once();

    mount_to_body(|| {
        view! { <DerivedSignals /> }
    })
}
