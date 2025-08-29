use leptos::prelude::*;

mod components;
mod counter_demos;

use counter_demos::CounterDemos;

// 💁 Run `trunk serve --open` to launch the app 🚀

pub fn main() {
    _ = console_log::init_with_level(log::Level::Debug);
    console_error_panic_hook::set_once();

    mount_to_body(|| {
        view! { <CounterDemos /> }
    })
}
