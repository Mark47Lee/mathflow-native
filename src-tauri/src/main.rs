#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]
#[derive(serde::Serialize)]
struct AppInfo { version: String, engine: &'static str }
#[tauri::command]
fn app_info() -> AppInfo {
    AppInfo { version: env!("CARGO_PKG_VERSION").into(), engine: "not_configured" }
}
fn main() {
    tauri::Builder::default()
        .invoke_handler(tauri::generate_handler![app_info])
        .run(tauri::generate_context!())
        .expect("MathFlow Native could not start");
}
