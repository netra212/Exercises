// Tauri setup for desktop wrapper around Leptos SSR application
// Dev-only version: connects to Leptos dev server on localhost:3000

const APP_TITLE: &str = "Rust UI";
const WINDOW_WIDTH: f64 = 1200.0;
const WINDOW_HEIGHT: f64 = 800.0;

// Mobile entry point - required for Android/iOS
#[cfg(mobile)]
#[tauri::mobile_entry_point]
fn mobile_main() {
    run();
}

pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_opener::init())
        .setup(|app| {
            let mut builder = tauri::WebviewWindowBuilder::new(
                app,
                "main",
                tauri::WebviewUrl::External("http://localhost:3000".parse().unwrap()),
            );

            // Desktop-only configuration
            #[cfg(not(any(target_os = "android", target_os = "ios")))]
            {
                builder = builder
                    .title(APP_TITLE)
                    .inner_size(WINDOW_WIDTH, WINDOW_HEIGHT)
                    .title_bar_style(tauri::TitleBarStyle::Overlay)
                    .hidden_title(true);
            }

            builder.build()?;
            Ok(())
        })
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
