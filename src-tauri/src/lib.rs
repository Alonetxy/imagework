mod commands;
mod encode;
mod output;
mod resize;

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_opener::init())
        .invoke_handler(tauri::generate_handler![
            commands::pick_images,
            commands::pick_output_dir,
            commands::process_images
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
