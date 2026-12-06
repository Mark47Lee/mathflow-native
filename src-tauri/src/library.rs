use rusqlite::{params, Connection, OptionalExtension};
use serde::{Deserialize, Serialize};
use std::{fs, path::{Path, PathBuf}, time::{Duration, SystemTime, UNIX_EPOCH}};
use tauri::Manager;
const SCHEMA: &str = include_str!("library.sql");
const LIST: &str = "SELECT id,latex,title,category,tags,source,saved,favorite,deleted,created,updated FROM formulas WHERE deleted=?1 AND (?2='all' OR ?2='trash' OR (?2='saved' AND saved=1) OR (?2='history' AND source='recognition') OR (?2='favorite' AND favorite=1)) AND instr(search_text,?3)>0 ORDER BY updated DESC,id DESC LIMIT 51 OFFSET ?4";
fn err(e: impl std::fmt::Display) -> String { e.to_string() }
fn now() -> i64 { SystemTime::now().duration_since(UNIX_EPOCH).unwrap_or_default().as_millis() as i64 }
fn open_db(path: &Path) -> Result<Connection,String> {
    let conn=Connection::open(path).map_err(err)?;
    conn.busy_timeout(Duration::from_secs(4)).map_err(err)?;
    let version:i64=conn.query_row("PRAGMA user_version",[],|r|r.get(0)).map_err(err)?;
    if version>1 {return Err("База создана более новой версией MathFlow".into());}
    if version==0 {conn.execute_batch(&format!("BEGIN IMMEDIATE; {SCHEMA} COMMIT;")).map_err(err)?;}
    Ok(conn)
}
fn root(app:&tauri::AppHandle)->Result<PathBuf,String>{let p=app.path().app_local_data_dir().map_err(err)?;fs::create_dir_all(&p).map_err(err)?;Ok(p)}
async fn db<T:Send+'static>(app:tauri::AppHandle, f:impl FnOnce(&Connection,&Path)->Result<T,String>+Send+'static)->Result<T,String>{
    let path=root(&app)?;
    tauri::async_runtime::spawn_blocking(move||{let c=open_db(&path.join("library.sqlite3"))?;f(&c,&path)}).await.map_err(err)?
}
#[derive(Serialize,Debug)]
pub struct Entry {id:i64,latex:String,title:String,category:String,tags:String,source:String,saved:bool,favorite:bool,deleted:bool,created:i64,updated:i64}
#[derive(Deserialize)]
pub struct Formula {latex:String,title:String,category:String,tags:String}
fn search_text(f:&Formula)->String{format!("{}\n{}\n{}\n{}",f.latex,f.title,f.category,f.tags).to_lowercase()}
fn validate(f:&Formula)->Result<(),String>{if f.latex.trim().is_empty()||f.latex.len()>400000||f.latex.chars().count()>100000||f.title.chars().count()>160||f.category.chars().count()>80||f.tags.chars().count()>300{return Err("Проверь длину формулы и её описания".into());}Ok(())}
fn insert(c:&Connection,f:&Formula,history:bool)->Result<i64,String>{validate(f)?;let t=now();c.execute("INSERT INTO formulas(latex,title,category,tags,search_text,source,saved,created,updated) VALUES (?1,?2,?3,?4,?5,?6,?7,?8,?8)",params![f.latex,f.title,f.category,f.tags,search_text(f),if history{"recognition"}else{"manual"},!history,t]).map_err(err)?;Ok(c.last_insert_rowid())}
fn list(c:&Connection,filter:&str,query:&str,offset:i64)->Result<Vec<Entry>,String>{if !["all","saved","history","favorite","trash"].contains(&filter)||query.chars().count()>300||!(0..=1_000_000).contains(&offset){return Err("Недопустимый фильтр".into());}
    let mut s=c.prepare(LIST).map_err(err)?;
    let rows=s.query_map(params![filter=="trash",filter,query.trim().to_lowercase(),offset],|r|Ok(Entry{id:r.get(0)?,latex:r.get(1)?,title:r.get(2)?,category:r.get(3)?,tags:r.get(4)?,source:r.get(5)?,saved:r.get(6)?,favorite:r.get(7)?,deleted:r.get(8)?,created:r.get(9)?,updated:r.get(10)?})).map_err(err)?;
    rows.collect::<Result<Vec<_>,_>>().map_err(err)
}
fn change(c:&Connection,id:i64,action:&str)->Result<(),String>{let sql=match action{"favorite"=>"UPDATE formulas SET favorite=1-favorite WHERE id=?1 AND deleted=0","save"=>"UPDATE formulas SET saved=1 WHERE id=?1 AND deleted=0","trash"=>"UPDATE formulas SET deleted=1 WHERE id=?1 AND deleted=0","restore"=>"UPDATE formulas SET deleted=0 WHERE id=?1 AND deleted=1",_=>return Err("Неизвестное действие".into())};if c.execute(sql,[id]).map_err(err)?!=1{return Err("Формула не найдена".into());}Ok(())}
fn update(c:&Connection,id:i64,f:&Formula)->Result<(),String>{validate(f)?;if c.execute("UPDATE formulas SET latex=?1,title=?2,category=?3,tags=?4,search_text=?5,saved=1,updated=?6 WHERE id=?7 AND deleted=0",params![f.latex,f.title,f.category,f.tags,search_text(f),now(),id]).map_err(err)?!=1{return Err("Формула не найдена".into());}Ok(())}
#[tauri::command] pub async fn library_list(app:tauri::AppHandle,filter:String,query:String,offset:i64)->Result<Vec<Entry>,String>{db(app,move|c,_|list(c,&filter,&query,offset)).await}
#[tauri::command] pub async fn library_save(app:tauri::AppHandle,formula:Formula,history:bool)->Result<i64,String>{db(app,move|c,_|insert(c,&formula,history)).await}
#[tauri::command] pub async fn library_update(app:tauri::AppHandle,id:i64,formula:Formula)->Result<(),String>{db(app,move|c,_|update(c,id,&formula)).await}
#[tauri::command] pub async fn library_change(app:tauri::AppHandle,id:i64,action:String)->Result<(),String>{db(app,move|c,_|change(c,id,&action)).await}
#[tauri::command] pub async fn draft_load(app:tauri::AppHandle)->Result<Option<String>,String>{db(app,|c,_|c.query_row("SELECT data FROM draft WHERE id=1",[],|r|r.get(0)).optional().map_err(err)).await}
#[tauri::command] pub async fn draft_save(app:tauri::AppHandle,data:String)->Result<(),String>{if data.len()>8*1024*1024{return Err("Черновик слишком большой".into());}let v:serde_json::Value=serde_json::from_str(&data).map_err(err)?;if v.get("version").and_then(|v|v.as_u64())!=Some(1){return Err("Неизвестный формат черновика".into());}db(app,move|c,_|{c.execute("INSERT INTO draft(id,data) VALUES(1,?1) ON CONFLICT(id) DO UPDATE SET data=excluded.data",[data]).map_err(err)?;Ok(())}).await}
#[tauri::command] pub async fn library_backup(app:tauri::AppHandle)->Result<String,String>{db(app,|c,root|{let dir=root.join("backups");fs::create_dir_all(&dir).map_err(err)?;let path=dir.join(format!("mathflow-{}.sqlite3",SystemTime::now().duration_since(UNIX_EPOCH).map_err(err)?.as_nanos()));let name=path.to_str().ok_or("Недопустимый путь")?;c.execute("VACUUM INTO ?1",[name]).map_err(err)?;Ok(name.to_owned())}).await}
#[tauri::command] pub async fn library_auto_backup(app:tauri::AppHandle)->Result<(),String>{db(app,|c,root|{
    let dir=root.join("backups");fs::create_dir_all(&dir).map_err(err)?;
    let day=SystemTime::now().duration_since(UNIX_EPOCH).map_err(err)?.as_secs()/86400;
    let path=dir.join(format!("auto-{day}.sqlite3"));
    if !path.exists(){let temp=tempfile::tempdir_in(&dir).map_err(err)?;let copy=temp.path().join("backup.sqlite3");
      c.execute("VACUUM INTO ?1",[copy.to_str().ok_or("Недопустимый путь")?]).map_err(err)?;
      fs::rename(copy,path).map_err(err)?;}
    Ok(())}).await}
// Recovery imports formulas from an app-owned backup; never replaces the live DB or draft.
#[tauri::command] pub async fn library_backups(app:tauri::AppHandle)->Result<Vec<String>,String>{db(app,|_,root|{
    let dir=root.join("backups");fs::create_dir_all(&dir).map_err(err)?;let mut names=Vec::new();
    for item in fs::read_dir(dir).map_err(err)?{let item=item.map_err(err)?;if item.file_type().map_err(err)?.is_file(){if let Some(name)=item.file_name().to_str(){if backup_name(name){names.push(name.to_owned());}}}}
    names.sort_by(|a,b|b.cmp(a));names.truncate(200);Ok(names)}).await}
fn backup_name(name:&str)->bool{let digits=name.strip_suffix(".sqlite3").and_then(|s|s.strip_prefix("auto-").or_else(||s.strip_prefix("mathflow-")));digits.is_some_and(|s|!s.is_empty()&&s.len()<=40&&s.bytes().all(|b|b.is_ascii_digit()))}
#[tauri::command] pub async fn library_import_backup(app:tauri::AppHandle,name:String)->Result<usize,String>{
    if !backup_name(&name){return Err("Недопустимое имя копии".into());}
    db(app,move|c,root|{let path=root.join("backups").join(name);
      if !fs::symlink_metadata(&path).map_err(err)?.file_type().is_file(){return Err("Копия не является обычным файлом".into());}
      if fs::metadata(&path).map_err(err)?.len()>256*1024*1024{return Err("Копия слишком большая".into());}
      let src=Connection::open_with_flags(path,rusqlite::OpenFlags::SQLITE_OPEN_READ_ONLY).map_err(err)?;
      let version:i64=src.query_row("PRAGMA user_version",[],|r|r.get(0)).map_err(err)?;if version!=1{return Err("Неподдерживаемая версия копии".into());}
      let integrity:String=src.query_row("PRAGMA quick_check(1)",[],|r|r.get(0)).map_err(err)?;if integrity!="ok"{return Err("Повреждённая копия".into());}
      let count:i64=src.query_row("SELECT count(*) FROM formulas WHERE deleted=0",[],|r|r.get(0)).map_err(err)?;if count>10000{return Err("Слишком много записей для импорта".into());}
      let mut stmt=src.prepare("SELECT latex,title,category,tags,source,saved,favorite,created,updated FROM formulas WHERE deleted=0").map_err(err)?;
      let mut rows=stmt.query([]).map_err(err)?;
      let tx=c.unchecked_transaction().map_err(err)?;let mut added=0;
      while let Some(r)=rows.next().map_err(err)?{let f=Formula{latex:r.get(0).map_err(err)?,title:r.get(1).map_err(err)?,category:r.get(2).map_err(err)?,tags:r.get(3).map_err(err)?};validate(&f)?;
        let source:String=r.get(4).map_err(err)?;let saved:bool=r.get(5).map_err(err)?;let favorite:bool=r.get(6).map_err(err)?;let created:i64=r.get(7).map_err(err)?;let updated:i64=r.get(8).map_err(err)?;
        added+=tx.execute("INSERT INTO formulas(latex,title,category,tags,search_text,source,saved,favorite,created,updated) SELECT ?1,?2,?3,?4,?5,?6,?7,?8,?9,?10 WHERE NOT EXISTS(SELECT 1 FROM formulas WHERE latex=?1 AND title=?2 AND category=?3 AND tags=?4 AND deleted=0)",params![f.latex,f.title,f.category,f.tags,search_text(&f),source,saved,favorite,created,updated]).map_err(err)?;
      }tx.commit().map_err(err)?;Ok(added)}).await}
#[cfg(test)] mod tests {use super::*;
fn example()->Formula{Formula{latex:"x^2".into(),title:"Алгебра".into(),category:"Уравнения".into(),tags:"степень".into()}}
#[test] fn lifecycle(){let c=open_db(Path::new(":memory:")).unwrap();let id=insert(&c,&example(),true).unwrap();assert_eq!(list(&c,"history","АЛГЕБРА",0).unwrap().len(),1);assert!(list(&c,"saved","",0).unwrap().is_empty());change(&c,id,"save").unwrap();change(&c,id,"favorite").unwrap();assert_eq!(list(&c,"favorite","степень",0).unwrap().len(),1);change(&c,id,"trash").unwrap();assert!(list(&c,"all","",0).unwrap().is_empty());assert_eq!(list(&c,"trash","",0).unwrap().len(),1);change(&c,id,"restore").unwrap();assert_eq!(list(&c,"saved","",0).unwrap().len(),1);}
#[test] fn edit_and_limits(){let c=open_db(Path::new(":memory:")).unwrap();let mut f=example();let id=insert(&c,&f,false).unwrap();f.latex="y^3".into();update(&c,id,&f).unwrap();assert_eq!(list(&c,"all","y^3",0).unwrap()[0].latex,"y^3");assert!(list(&c,"all","x^2",0).unwrap().is_empty());f.latex=" ".into();assert!(insert(&c,&f,false).is_err());assert!(change(&c,id,"DROP TABLE").is_err());}
#[test] fn persist_and_backup(){let dir=tempfile::tempdir().unwrap();let p=dir.path().join("db.sqlite3");let backup=dir.path().join("backup.sqlite3");{let c=open_db(&p).unwrap();insert(&c,&example(),false).unwrap();c.execute("INSERT INTO draft VALUES(1,?1)",["{}"] ).unwrap();c.execute("VACUUM INTO ?1",[backup.to_str().unwrap()]).unwrap();}let c=open_db(&backup).unwrap();assert_eq!(list(&c,"all","",0).unwrap().len(),1);let data:String=c.query_row("SELECT data FROM draft",[],|r|r.get(0)).unwrap();assert_eq!(data,"{}");}
}
