fn main() {
    tauri::Builder::default()
        .run(tauri::generate_context!())
        .expect("WebView2 test window failed");
}
