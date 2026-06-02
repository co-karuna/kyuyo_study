#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    #[allow(unused_mut)]
    let mut builder = tauri::Builder::default();

    // 本番ビルドのみ localhost プラグインでアセットを HTTP 配信する。
    // これにより WebView のオリジンが http://localhost になり Cookie が動作する。
    // 開発時は devUrl (trunk serve) が HTTP で配信するため不要。
    #[cfg(not(debug_assertions))]
    let port = {
        let port = portpicker::pick_unused_port().expect("failed to find unused port");
        builder = builder.plugin(tauri_plugin_localhost::Builder::new(port).build());
        port
    };

    builder
        .setup(move |_app| {
            #[cfg(not(debug_assertions))]
            {
                use tauri::Manager;
                let url = format!("http://localhost:{port}");
                let webview_window = _app.get_webview_window("main").unwrap();
                let _ = webview_window.navigate(url.parse().unwrap());
            }
            Ok(())
        })
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
