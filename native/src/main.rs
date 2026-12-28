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
            db.import(file.path()).map_err(|e| format!("{e:#}"))?;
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
#[tauri::command]
fn search(text: String) -> Result<(), String> {
    let text = text.trim();
    if text.is_empty() || text.chars().count() > 2000 {
        return Err("Select up to 2,000 characters.".into());
    }
    let mut url = url::Url::parse("https://www.google.com/search").unwrap();
    url.query_pairs_mut().append_pair("q", text);
    open::that(url.as_str()).map_err(|e| e.to_string())
}
fn main() {
    let result = tauri::Builder::default()
        .invoke_handler(tauri::generate_handler![
            library, read_book, fullscreen, search
        ])
        .setup(|app| {
            let test = std::env::var_os("MARGINALIA_LAB_TEST").map(PathBuf::from);
            let base = test.clone().unwrap_or(app.path().app_local_data_dir()?);
            let root = base.join("Library");
            std::fs::create_dir_all(&base)?;
            if test.is_none() && std::env::args().any(|a| a == "--copy-electron") {
                Library::copy_from(&app.path().data_dir()?.join("epub-reader"), &root)?;
            }
            let db = Library::open(root)?;
            if test.is_some() && base.join("sample.epub").exists() {
                db.import(&base.join("sample.epub"))?;
            }
            app.manage(Mutex::new(db));
            let mut builder =
                tauri::WebviewWindowBuilder::new(app, "main", tauri::WebviewUrl::default())
                    .title("Marginalia Lab")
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
            .set_title("Marginalia Lab")
            .set_description(e.to_string())
            .show();
    }
}
