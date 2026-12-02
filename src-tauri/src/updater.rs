//! Automatic updates through GitHub Releases (tauri-plugin-updater).
//!
//! The app reads `latest.json` from the latest release (endpoint and public key in
//! `tauri.conf.json` › `plugins.updater`), downloads the new AppImage, checks its signature and
//! replaces the running AppImage file. The new version starts on the next launch (or right away
//! with `app_restart`).
//!
//! Only the AppImage can update itself (`APPIMAGE` is set by the AppImage runtime). Notebooks,
//! settings and edited skills live in the data folder, outside the AppImage, so an update never
//! touches them.

use serde::Serialize;
use serde_json::{json, Value};
use std::sync::Mutex;
use tauri::{AppHandle, Emitter, Manager, State};
use tauri_plugin_updater::{Update, UpdaterExt};

use crate::i18n;
use crate::tr;

/// The update found by the last `update_check`, waiting for `update_download`.
#[derive(Default)]
pub struct UpdateState(Mutex<Option<Update>>);

#[derive(Serialize, Clone)]
#[serde(rename_all = "camelCase")]
struct Progress {
    downloaded: u64,
    total: Option<u64>,
}

/// True when running from an AppImage, the only format that can replace itself.
fn can_self_update() -> bool {
    std::env::var_os("APPIMAGE").is_some()
}

/// `{version, updatable}` for the Settings dialog.
#[tauri::command]
pub fn app_info(app: AppHandle) -> Value {
    json!({
        "version": app.package_info().version.to_string(),
        "updatable": can_self_update(),
    })
}

/// Asks the release server for a newer version. `null` when up to date.
#[tauri::command]
pub async fn update_check(app: AppHandle, state: State<'_, UpdateState>) -> Result<Option<Value>, String> {
    let lang = i18n::current(&app);
    let updater = app
        .updater()
        .map_err(|e| tr!(lang, "Updates are not available: {e}", "As atualizações não estão disponíveis: {e}"))?;
    let found = updater.check().await.map_err(|e| {
        tr!(lang, "Could not check for updates: {e}", "Não consegui procurar atualizações: {e}")
    })?;
    let info = found.as_ref().map(|u| {
        json!({
            "version": u.version,
            "currentVersion": u.current_version,
            "notes": u.body.clone().unwrap_or_default(),
            "date": u.date.map(|d| d.to_string()),
        })
    });
    *state.0.lock().map_err(|_| tr!(lang, "Internal error (update state).", "Erro interno (estado da atualização)."))? = found;
    Ok(info)
}

/// Downloads and installs the update found by `update_check`. Emits `update-progress`.
#[tauri::command]
pub async fn update_download(app: AppHandle) -> Result<(), String> {
    let lang = i18n::current(&app);
    if !can_self_update() {
        return Err(tr!(
            lang,
            "Only the AppImage version can update itself. Download the new version from the releases page.",
            "Só a versão AppImage consegue se atualizar sozinha. Baixe a versão nova na página de releases."
        ));
    }
    let pending = {
        let state = app.state::<UpdateState>();
        let mut guard = state
            .0
            .lock()
            .map_err(|_| tr!(lang, "Internal error (update state).", "Erro interno (estado da atualização)."))?;
        guard.take()
    };
    let Some(update) = pending else {
        return Err(tr!(lang, "There is no update to download.", "Não há atualização para baixar."));
    };
    let mut downloaded: u64 = 0;
    let emitter = app.clone();
    update
        .download_and_install(
            move |chunk, total| {
                downloaded += chunk as u64;
                let _ = emitter.emit("update-progress", Progress { downloaded, total });
            },
            || {},
        )
        .await
        .map_err(|e| tr!(lang, "Could not install the update: {e}", "Não consegui instalar a atualização: {e}"))
}

/// Restarts the app (used after an update was installed).
#[tauri::command]
pub fn app_restart(app: AppHandle) {
    app.restart();
}
