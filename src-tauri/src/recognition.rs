use serde::{Deserialize, Serialize};
use std::{
    fs::{self, File},
    path::PathBuf,
    process::{Child, Command, Stdio},
    sync::{Arc, Mutex, MutexGuard},
    thread,
    time::{Duration, Instant},
};
use tauri::{AppHandle, Manager, State};

const MAX_BYTES: usize = 16 * 1024 * 1024;
const MODELS: [&str; 3] = ["PP-FormulaNet_plus-M", "PP-FormulaNet_plus-S", "PP-FormulaNet-S"];
const TIMEOUT: Duration = Duration::from_secs(600);

#[derive(Default)]
struct Inner { busy: bool, cancelled: bool, closing: bool, active_id: Option<String>, cancelled_id: Option<String>, child: Option<Child> }
#[derive(Clone, Default)]
pub struct Engine(Arc<Mutex<Inner>>);
impl Engine {
    fn lock(&self) -> MutexGuard<'_, Inner> { self.0.lock().unwrap_or_else(|e| e.into_inner()) }
    fn reserve(&self, request_id: &str) -> Result<Job, String> {
        let mut inner = self.lock();
        if inner.busy || inner.closing { return Err("Другая операция ещё выполняется.".into()); }
        if inner.cancelled_id.as_deref() == Some(request_id) { return Err("Распознавание отменено.".into()); }
        inner.busy = true;
        inner.active_id = Some(request_id.to_owned());
        inner.cancelled = false;
        Ok(Job(self.clone()))
    }
    fn cancel_job(&self, request_id: String) {
        let mut inner = self.lock();
        if inner.active_id.as_deref() == Some(request_id.as_str()) {
            inner.cancelled = true;
            if let Some(child) = inner.child.as_mut() { let _ = child.kill(); }
        }
        inner.cancelled_id = Some(request_id);
    }
    pub fn shutdown(&self) {
        let mut inner = self.lock();
        inner.cancelled = true;
        inner.closing = true;
        if let Some(child) = inner.child.as_mut() { let _ = child.kill(); }
    }
}
struct Job(Engine);
impl Drop for Job {
    fn drop(&mut self) {
        let mut inner = self.0.lock();
        if let Some(mut child) = inner.child.take() { let _ = child.kill(); let _ = child.wait(); }
        inner.busy = false;
        inner.active_id = None;
    }
}
#[derive(Serialize)]
pub struct EngineStatus { configured: bool, busy: bool }
#[derive(Deserialize, Serialize, Debug)]
pub struct Recognition { latex: String, model: String, load_seconds: f64, inference_seconds: f64 }
#[derive(Deserialize)]
struct Reply { result: Option<Recognition>, error: Option<String> }

fn paths(app: &AppHandle) -> Result<(PathBuf, PathBuf), String> {
    // No paths or executable arguments from the webview. The developer chooses Python in the shell.
    let python = std::env::var_os("MATHFLOW_PYTHON").map(PathBuf::from)
        .ok_or("Сначала укажи MATHFLOW_PYTHON и перезапусти приложение.")?;
    if !python.is_absolute() || !python.is_file() { return Err("MATHFLOW_PYTHON должен указывать на существующий python.exe.".into()); }
    let script = if cfg!(debug_assertions) {
        PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../engine/recognize.py")
    } else {
        app.path().resource_dir().map_err(|e| e.to_string())?.join("engine/recognize.py")
    };
    if !script.is_file() { return Err("Файл движка recognize.py не найден.".into()); }
    Ok((python, script))
}
fn validate_png(bytes: &[u8]) -> Result<(), String> {
    if bytes.len() < 33 || bytes.len() > MAX_BYTES || !bytes.starts_with(b"\x89PNG\r\n\x1a\n") || &bytes[12..16] != b"IHDR" {
        return Err("Ожидается PNG размером до 16 МБ.".into());
    }
    let w = u32::from_be_bytes(bytes[16..20].try_into().unwrap());
    let h = u32::from_be_bytes(bytes[20..24].try_into().unwrap());
    if w == 0 || h == 0 || u64::from(w)*u64::from(h) > 12_000_000 { return Err("Изображение слишком большое.".into()); }
    Ok(())
}
#[tauri::command]
pub fn recognition_status(app: AppHandle, engine: State<'_, Engine>) -> EngineStatus {
    EngineStatus { configured: paths(&app).is_ok(), busy: engine.lock().busy }
}
#[tauri::command]
pub fn cancel_recognition(engine: State<'_, Engine>, request_id: String) { if valid_id(&request_id) { engine.cancel_job(request_id); } }
fn valid_id(id: &str) -> bool { !id.is_empty() && id.len() <= 64 && id.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'-') }
#[tauri::command]
pub async fn recognize_formula(app: AppHandle, engine: State<'_, Engine>, bytes: Vec<u8>, model: String, request_id: String) -> Result<Recognition, String> {
    if !valid_id(&request_id) { return Err("Некорректный идентификатор запроса.".into()); }
    validate_png(&bytes)?;
    if !MODELS.contains(&model.as_str()) { return Err("Неизвестная модель.".into()); }
    let (python, script) = paths(&app)?;
    let job = engine.reserve(&request_id)?;
    tauri::async_runtime::spawn_blocking(move || execute(job, python, script, bytes, model))
        .await.map_err(|e| format!("Ошибка задачи: {e}"))?
}
fn execute(job: Job, python: PathBuf, script: PathBuf, bytes: Vec<u8>, model: String) -> Result<Recognition, String> {
    let temp = tempfile::Builder::new().prefix("mathflow-native-").tempdir().map_err(|e| e.to_string())?;
    let job = job; // terminate/reap child before temporary files are removed
    let input = temp.path().join("formula.png");
    let output = temp.path().join("reply.json");
    let log = temp.path().join("engine.log");
    fs::write(&input, bytes).map_err(|e| e.to_string())?;
    let stderr = File::create(&log).map_err(|e| e.to_string())?;
    let mut cmd = Command::new(python);
    cmd.arg("-u").arg(script).arg("--input").arg(&input).arg("--output").arg(&output).arg("--model").arg(&model)
        .current_dir(temp.path()).env("PYTHONUTF8", "1").stdin(Stdio::null()).stdout(Stdio::null()).stderr(Stdio::from(stderr));
    #[cfg(windows)] { use std::os::windows::process::CommandExt; cmd.creation_flags(0x08000000); }
    {
        let mut inner = job.0.lock();
        if inner.cancelled || inner.closing { return Err("Распознавание отменено.".into()); }
        inner.child = Some(cmd.spawn().map_err(|e| format!("Не удалось запустить Python: {e}"))?);
    }
    let started = Instant::now();
    let status = loop {
        {
            let mut inner = job.0.lock();
            if inner.cancelled { return Err("Распознавание отменено.".into()); }
            if started.elapsed() > TIMEOUT { return Err("Истекло время ожидания движка (10 минут).".into()); }
            if let Some(status) = inner.child.as_mut().ok_or("Движок не запущен")?.try_wait().map_err(|e| e.to_string())? {
                inner.child = None;
                break status;
            }
        }
        thread::sleep(Duration::from_millis(100));
    };
    if !status.success() || !output.is_file() {
        return Err(format!("Python завершился без результата ({status}). Проверь окружение PaddleOCR."));
    }
    if fs::metadata(&output).map_err(|e| e.to_string())?.len() > 1_500_000 { return Err("Ответ движка слишком большой.".into()); }
    let reply: Reply = serde_json::from_slice(&fs::read(output).map_err(|e| e.to_string())?).map_err(|e| format!("Ошибка ответа движка: {e}"))?;
    let result = reply.result.ok_or_else(|| reply.error.unwrap_or_else(|| "Нет результата.".into()))?;
    if result.model != model || result.latex.trim().is_empty() || result.latex.chars().count() > 100_000 { return Err("Недопустимый ответ движка.".into()); }
    Ok(result)
}
#[cfg(test)]
mod tests {
    use super::*;
    fn png(w:u32,h:u32)->Vec<u8>{let mut v=vec![0;33];v[..8].copy_from_slice(b"\x89PNG\r\n\x1a\n");v[12..16].copy_from_slice(b"IHDR");v[16..20].copy_from_slice(&w.to_be_bytes());v[20..24].copy_from_slice(&h.to_be_bytes());v}
    #[test] fn rejects_invalid_images(){assert!(validate_png(b"not png").is_err());assert!(validate_png(&png(0,1)).is_err());assert!(validate_png(&png(8000,8000)).is_err());assert!(validate_png(&png(1200,760)).is_ok());}
    #[test] fn only_one_job(){let engine=Engine::default();let job=engine.reserve("a").unwrap();assert!(engine.reserve("b").is_err());drop(job);assert!(engine.reserve("b").is_ok());}
    #[test] fn cancel_before_start(){let engine=Engine::default();engine.cancel_job("a".into());assert!(engine.reserve("a").is_err());assert!(engine.reserve("b").is_ok());}
    #[test] fn closing_prevents_new_jobs(){let engine=Engine::default();engine.shutdown();assert!(engine.reserve("a").is_err());}
}
