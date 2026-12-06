#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]
use std::{fs::{self, OpenOptions}, io::Write, time::{SystemTime, UNIX_EPOCH}};
use tauri::Manager;
mod recognition;
mod library;
mod export;
#[derive(serde::Serialize)]
struct AppInfo { version: String, engine: &'static str }
#[tauri::command]
fn app_info() -> AppInfo {
    AppInfo { version: env!("CARGO_PKG_VERSION").into(), engine: "paddleocr_cpu" }
}
// Only writes a generated PNG to an application-owned directory. No caller-supplied paths.
#[tauri::command]
fn export_ink_png(app: tauri::AppHandle, bytes: Vec<u8>) -> Result<String, String> {
    if bytes.len() < 33 || bytes.len() > 16 * 1024 * 1024 || !bytes.starts_with(b"\x89PNG\r\n\x1a\n") {
        return Err("Недопустимое изображение PNG".into());
    }
    let dir = app.path().app_local_data_dir().map_err(|e| e.to_string())?.join("exports");
    fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
    let stamp = SystemTime::now().duration_since(UNIX_EPOCH).map_err(|e| e.to_string())?.as_nanos();
    let path = dir.join(format!("formula-{stamp}.png"));
    let mut file = OpenOptions::new().write(true).create_new(true).open(&path).map_err(|e| e.to_string())?;
    if let Err(e) = file.write_all(&bytes).and_then(|_| file.sync_all()) {
        drop(file);
        let _ = fs::remove_file(&path);
        return Err(e.to_string());
    }
    Ok(path.to_string_lossy().into_owned())
}
fn main() {
    tauri::Builder::default()
        .manage(recognition::Engine::default())
        .invoke_handler(tauri::generate_handler![app_info, export_ink_png, export::export_word, recognition::release_model, recognition::recognition_status, recognition::recognize_formula, recognition::cancel_recognition, library::library_list, library::library_save, library::library_update, library::library_change, library::draft_load, library::draft_save, library::library_backup, library::library_auto_backup, library::library_backups, library::library_import_backup])
        .build(tauri::generate_context!())
        .expect("MathFlow Native could not start")
        .run(|app, event| {
            if matches!(event, tauri::RunEvent::Exit) { app.state::<recognition::Engine>().shutdown(); }
        });
}
