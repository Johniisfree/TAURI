use tauri::Manager;
use tauri::menu::{Menu, Submenu, PredefinedMenuItem};

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .setup(|app| {
            let app_handle = app.handle().clone();

            // Native Menu System
            if let Ok(quit_item) = PredefinedMenuItem::quit(app, None::<&str>) {
                if let Ok(file_menu) = Submenu::with_items(app, "File", true, &[&quit_item]) {
                    if let Ok(menu) = Menu::with_items(app, &[&file_menu]) {
                        let _ = app.set_menu(menu);
                    }
                }
            }

            // Create main window dynamically to apply initialization scripts safely
            let url: url::Url = "https://lovart.ai".parse().unwrap();
            let main_window = tauri::WebviewWindowBuilder::new(
                app,
                "main",
                tauri::WebviewUrl::External(url)
            )
            .title("爱瑟菲室内设计事务所")
            .maximized(true)
            .visible(false)
            .initialization_script(r#"
                // UI & Keyboard control block
                document.addEventListener('keydown', (e) => {
                    // Block inspect element
                    if (e.key === 'F12') e.preventDefault();
                    if (e.ctrlKey && e.shiftKey && e.key === 'I') e.preventDefault();
                    
                    // Remap refresh
                    if ((e.ctrlKey || e.metaKey) && e.key === 'r') {
                        e.preventDefault();
                        window.location.reload();
                    }
                });
                
                // Hide context menu to avoid "View Source" exposure
                document.addEventListener('contextmenu', (e) => {
                    e.preventDefault();
                });
            "#)
            .build()
            .unwrap();

            // Splash Screen Coordinator Thread
            std::thread::spawn(move || {
                std::thread::sleep(std::time::Duration::from_secs(3));
                let _ = main_window.show();
                let _ = main_window.set_focus();
                
                if let Some(splash) = app_handle.get_webview_window("splashscreen") {
                    let _ = splash.close();
                }
            });

            Ok(())
        })
        .plugin(tauri_plugin_opener::init())
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
