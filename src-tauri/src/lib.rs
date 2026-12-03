mod ai;
#[cfg(target_os = "linux")]
mod desktop;
mod extract;
mod i18n;
mod settings;
mod search;
mod skills;
mod storage;
mod updater;
mod web;

pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_updater::Builder::new().build())
        .manage(ai::AppState::default())
        .manage(updater::UpdateState::default())
        .setup(|_app| {
            #[cfg(target_os = "linux")]
            {
                let handle = _app.handle().clone();
                std::thread::spawn(move || desktop::integrate(&handle));
            }
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            storage::list_notebooks,
            storage::create_notebook,
            storage::load_notebook,
            storage::save_notebook,
            storage::delete_notebook,
            extract::pick_source_files,
            extract::extract_text,
            extract::save_text_file,
            web::fetch_url,
            web::link_preview,
            web::open_url,
            search::web_search,
            settings::get_settings,
            settings::save_settings,
            ai::ai_providers,
            ai::ai_status,
            ai::ai_list_models,
            ai::ai_send,
            ai::ai_cancel,
            skills::skills_sync,
            skills::skills_open_folder,
            updater::app_info,
            updater::update_check,
            updater::update_download,
            updater::app_restart,
        ])
        .run(tauri::generate_context!())
        .expect("error while running Planst");
}
