mod tool_installer;

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_clipboard_manager::init())
        .plugin(tauri_plugin_opener::init())
        .invoke_handler(tauri::generate_handler![
            tool_installer::load_password_generator,
            tool_installer::install_password_generator,
            tool_installer::uninstall_password_generator,
        ])
        .run(tauri::generate_context!())
        .expect("error while running Tauri application");
}
