use std::{fs, path::PathBuf, process::{Command,Stdio}, time::{Duration,Instant,SystemTime,UNIX_EPOCH}};
use tauri::Manager;
#[tauri::command]
pub async fn export_word(app:tauri::AppHandle, formulas:Vec<String>)->Result<String,String>{
    if formulas.is_empty()||formulas.len()>100||formulas.iter().any(|f|f.len()>500_000)||formulas.iter().map(String::len).sum::<usize>()>4_000_000{return Err("Недопустимый размер экспорта".into());}
    let (python,recognizer)=crate::recognition::paths(&app)?;
    let script=recognizer.with_file_name("word_export.py");
    let dir=app.path().app_local_data_dir().map_err(|e|e.to_string())?.join("exports");
    tauri::async_runtime::spawn_blocking(move||{
        let err=|e:std::io::Error|e.to_string();
        fs::create_dir_all(&dir).map_err(err)?;
        let temp=tempfile::Builder::new().prefix("mathflow-word-").tempdir_in(&dir).map_err(err)?;
        let input=temp.path().join("mathml.json");let output=temp.path().join("result.docx");let reply=temp.path().join("reply.json");
        fs::write(&input,serde_json::to_vec(&formulas).map_err(|e|e.to_string())?).map_err(err)?;
        let mut cmd=Command::new(python);cmd.arg(script).arg("--input").arg(input).arg("--output").arg(&output).arg("--reply").arg(&reply).env("PYTHONUTF8","1").stdin(Stdio::null()).stdout(Stdio::null()).stderr(Stdio::null());
        #[cfg(windows)] {use std::os::windows::process::CommandExt;cmd.creation_flags(0x08000000);}
        let mut child=cmd.spawn().map_err(err)?;let start=Instant::now();
        loop {match child.try_wait(){Ok(Some(status))=>{if !status.success(){return Err(format!("Ошибка Word: {status}"));}break;},Ok(None)=>{},Err(e)=>{let _=child.kill();let _=child.wait();return Err(e.to_string());}}
            if start.elapsed()>Duration::from_secs(30){let _=child.kill();let _=child.wait();return Err("Истекло время экспорта".into());}std::thread::sleep(Duration::from_millis(50));}
        let v:serde_json::Value=serde_json::from_slice(&fs::read(reply).map_err(err)?).map_err(|e|e.to_string())?;
        if v.get("ok").and_then(|x|x.as_bool())!=Some(true){return Err(v.get("error").and_then(|x|x.as_str()).unwrap_or("Ошибка конвертации").to_owned());}
        let stamp=SystemTime::now().duration_since(UNIX_EPOCH).map_err(|e|e.to_string())?.as_nanos();
        let dest:PathBuf=dir.join(format!("formulas-{stamp}.docx"));
        fs::rename(output,&dest).map_err(err)?;Ok(dest.to_string_lossy().into_owned())
    }).await.map_err(|e|e.to_string())?
}
