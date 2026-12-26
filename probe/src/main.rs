fn main() {
    let profile = std::env::var_os("WEBVIEW2_USER_DATA_FOLDER").expect("Launch via probe/check.cjs");
    let args = std::env::var("WEBVIEW2_ADDITIONAL_BROWSER_ARGUMENTS").expect("Missing test port");
    tauri::Builder::default()
        .setup(move |app| {
            tauri::WebviewWindowBuilder::new(app, "probe", tauri::WebviewUrl::default())
                .title("Marginalia WebView2 test")
                .inner_size(1200.0, 800.0)
                .data_directory(profile.into())
                .additional_browser_args(&args)
                .build()?;
            println!("Tauri WebView created");
            Ok(())
        })
        .run(tauri::generate_context!())
        .expect("WebView2 test window failed");
}
