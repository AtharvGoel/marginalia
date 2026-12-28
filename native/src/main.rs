#![windows_subsystem = "windows"]
use marginalia_lab::library::Library;
use serde_json::Value;
use std::{path::PathBuf, sync::Mutex};
use tauri::{Manager, State, WebviewWindow};
type Db = Mutex<Library>;
fn locked(db: &Db) -> Result<std::sync::MutexGuard<'_, Library>, String> {
    db.lock().map_err(|_| "Library unavailable".to_owned())
}
#[tauri::command]
async fn library(db: State<'_, Db>, op: String, id: String, value: Value) -> Result<Value, String> {
    if op == "import" {
        let selected = rfd::AsyncFileDialog::new()
            .add_filter("EPUB books", &["epub"])
            .pick_files()
            .await
            .unwrap_or_default();
        let mut db = locked(&db)?;
        for file in selected {
            db.import(file.path()).map_err(|e| {
                format!(
                    "Could not add this EPUB. {e} Check that the book is complete and DRM-free."
                )
            })?;
        }
        return db.run("list", "", Value::Null).map_err(|e| e.to_string());
    }
    locked(&db)?
        .run(&op, &id, value)
        .map_err(|e| format!("{e:#}"))
}
#[tauri::command]
async fn read_book(db: State<'_, Db>, id: String) -> Result<tauri::ipc::Response, String> {
    locked(&db)?
        .read(&id)
        .map(tauri::ipc::Response::new)
        .map_err(|e| format!("{e:#}"))
}
#[tauri::command]
fn fullscreen(window: WebviewWindow, mode: &str) -> Result<bool, String> {
    let current = window.is_fullscreen().map_err(|e| e.to_string())?;
    let next = match mode {
        "toggle" => !current,
        "on" => true,
        "off" => false,
        _ => current,
    };
    if next != current {
        window.set_fullscreen(next).map_err(|e| e.to_string())?;
    }
    Ok(next)
}
fn search_url(text: &str) -> Result<url::Url, String> {
    let text = text.trim();
    if text.is_empty() || text.chars().count() > 2000 {
        return Err("Select up to 2,000 characters.".into());
    }
    let mut url = url::Url::parse("https://www.google.com/search").unwrap();
    url.query_pairs_mut().append_pair("q", text);
    Ok(url)
}
#[tauri::command]
fn search(text: String) -> Result<(), String> {
    let url = search_url(&text)?;
    if cfg!(feature = "automation") {
        if let Some(dir) = std::env::var_os("MARGINALIA_LAB_TEST") {
            return std::fs::write(PathBuf::from(dir).join("search-url.txt"), url.as_str())
                .map_err(|e| e.to_string());
        }
    }
    open::that(url.as_str()).map_err(|_| "Unable to open your default browser.".to_string())
}
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
struct Startup {
    _lock: std::fs::File,
    root: PathBuf,
    source: PathBuf,
    busy: AtomicBool,
    completed: AtomicUsize,
    total: AtomicUsize,
}
#[tauri::command]
fn migration_status(state: State<'_, Startup>) -> (usize, usize) {
    (
        state.completed.load(Ordering::Relaxed),
        state.total.load(Ordering::Relaxed),
    )
}
#[tauri::command]
async fn initialize(
    app: tauri::AppHandle,
    window: WebviewWindow,
    action: String,
) -> Result<bool, String> {
    let state = app.state::<Startup>();
    if app.try_state::<Db>().is_some() {
        return Ok(true);
    }
    if action == "later" {
        window
            .close()
            .map_err(|_| "Close this window and reopen when ready.")?;
        return Ok(false);
    }
    if action == "check" && !state.root.exists() && state.source.join("library.sqlite").is_file() {
        return Ok(false);
    }
    if state.busy.swap(true, Ordering::SeqCst) {
        return Err("Please wait for the library to finish opening.".into());
    }
    let handle = app.clone();
    let result=tauri::async_runtime::spawn_blocking(move||->Result<bool,String>{
 let s=handle.state::<Startup>();
 if action=="copy"{
 Library::copy_progress(&s.source,&s.root,|done,total|{
 s.total.store(total,Ordering::Relaxed);s.completed.store(done,Ordering::Relaxed);
 }).map_err(|e|format!("Copy stopped. {} Close Electron, check the original files and retry. Your originals are unchanged.",e))?;
 }
 let db=Library::open(s.root.clone()).map_err(|e|format!("Unable to open the library. {} Check disk space and permissions, or restore a backup.",e))?;
 handle.manage(Mutex::new(db));Ok(true)
 }).await.map_err(|_|"Library startup was interrupted. Reopen Marginalia.".to_string());
    state.busy.store(false, Ordering::SeqCst);
    result?
}
#[tauri::command]
fn extra_fonts() -> serde_json::Value {
    use base64::{engine::general_purpose::STANDARD, Engine};
    use sha2::{Digest, Sha256};
    let mut result = serde_json::json!({});
    if let Ok(exe) = std::env::current_exe() {
        if let Some(dir) = exe.parent() {
            for (font, hash) in [
                (
                    "Lora",
                    "822A6621CCBE8D97D20AC88C1C41F5615C9C2C202EAA75F272CD452AAC6475A7",
                ),
                (
                    "Literata",
                    "B41138C9373112F32ABB589CC22E8674B06ED4048B0C513BE922BDD26F274440",
                ),
            ] {
                let path = dir.join("Fonts").join(format!("{font}.ttf"));
                if path.metadata().is_ok_and(|x| x.len() < 1024 * 1024) {
                    if let Ok(data) = std::fs::read(path) {
                        if format!("{:X}", Sha256::digest(&data)) == hash {
                            result[font] = Value::String(format!(
                                "data:font/ttf;base64,{}",
                                STANDARD.encode(data)
                            ));
                        }
                    }
                }
            }
        }
    }
    result
}
fn main() {
    let result = tauri::Builder::default()
        .invoke_handler(tauri::generate_handler![
            extra_fonts,
            library,
            read_book,
            fullscreen,
            search,
            initialize,
            migration_status
        ])
        .setup(|app| {
            let test = if cfg!(feature = "automation") {
                std::env::var_os("MARGINALIA_LAB_TEST").map(PathBuf::from)
            } else {
                None
            };
            let base = test.clone().unwrap_or(if cfg!(feature = "stable") {
                app.path().local_data_dir()?.join("MarginaliaTauri")
            } else {
                app.path().app_local_data_dir()?
            });
            let root = base.join("Library");
            std::fs::create_dir_all(&base)?;
            let file = std::fs::OpenOptions::new()
                .read(true)
                .write(true)
                .create(true)
                .truncate(false)
                .open(base.join("instance.lock"))?;
            if file.try_lock().is_err() {
                if test.is_none() {
                    rfd::MessageDialog::new()
                        .set_title("Marginalia")
                        .set_description(
                            "Marginalia is already running. Switch to its open window.",
                        )
                        .show();
                }
                std::process::exit(0);
            }
            let source = if test.is_some() {
                base.join("electron-source")
            } else {
                app.path().data_dir()?.join("epub-reader")
            };
            if test.is_some() && base.join("sample.epub").exists() {
                let db = Library::open(root.clone())?;
                db.import(&base.join("sample.epub"))?;
            }
            app.manage(Startup {
                _lock: file,
                root,
                source,
                busy: AtomicBool::new(false),
                completed: AtomicUsize::new(0),
                total: AtomicUsize::new(0),
            });
            let mut builder =
                tauri::WebviewWindowBuilder::new(app, "main", tauri::WebviewUrl::default())
                    .title(if cfg!(feature = "stable") {
                        "Marginalia"
                    } else {
                        "Marginalia — Preview"
                    })
                    .inner_size(1280., 850.)
                    .min_inner_size(820., 600.)
                    .data_directory(base.join("WebView"))
                    .on_navigation(|url| {
                        matches!(url.scheme(), "http" | "https")
                            && url.host_str() == Some("tauri.localhost")
                    });
            if test.is_some() {
                if let Ok(port) = std::env::var("MARGINALIA_LAB_PORT") {
                    let port: u16 = port.parse()?;
                    builder =
                        builder.additional_browser_args(&format!("--remote-debugging-port={port}"));
                }
            }
            builder.build()?;
            Ok(())
        })
        .run(tauri::generate_context!());
    if let Err(e) = result {
        rfd::MessageDialog::new()
            .set_title("Marginalia")
            .set_description(e.to_string())
            .show();
    }
}
