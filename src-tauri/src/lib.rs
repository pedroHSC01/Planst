mod ai;
mod extract;
mod i18n;
mod settings;
mod storage;

pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_dialog::init())
        .manage(ai::AppState::default())
        .invoke_handler(tauri::generate_handler![
            storage::list_notebooks,
            storage::create_notebook,
            storage::load_notebook,
            storage::save_notebook,
            storage::delete_notebook,
            extract::pick_source_files,
            extract::extract_text,
            extract::save_text_file,
            settings::get_settings,
            settings::save_settings,
            ai::ai_providers,
            ai::ai_status,
            ai::ai_list_models,
            ai::ai_send,
            ai::ai_cancel,
        ])
        .run(tauri::generate_context!())
        .expect("error while running Planst");
}
