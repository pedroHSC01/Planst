use serde_json::{json, Value};
use std::fs;
use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};
use tauri::{AppHandle, Manager};

use crate::i18n::{self, Lang};
use crate::tr;

pub fn data_dir(app: &AppHandle, lang: Lang) -> Result<PathBuf, String> {
    let dir = app.path().app_data_dir().map_err(|e| {
        tr!(lang, "Could not locate the app data folder: {e}", "Não consegui localizar a pasta de dados do app: {e}")
    })?;
    fs::create_dir_all(&dir)
        .map_err(|e| tr!(lang, "Could not create the data folder: {e}", "Não consegui criar a pasta de dados: {e}"))?;
    Ok(dir)
}

fn notebooks_dir(app: &AppHandle, lang: Lang) -> Result<PathBuf, String> {
    let dir = data_dir(app, lang)?.join("notebooks");
    fs::create_dir_all(&dir).map_err(|e| {
        tr!(lang, "Could not create the notebooks folder: {e}", "Não consegui criar a pasta de cadernos: {e}")
    })?;
    Ok(dir)
}

fn valid_id(id: &str) -> bool {
    !id.is_empty() && id.len() <= 64 && id.chars().all(|c| c.is_ascii_alphanumeric() || c == '_' || c == '-')
}

fn notebook_path(app: &AppHandle, id: &str, lang: Lang) -> Result<PathBuf, String> {
    if !valid_id(id) {
        return Err(lang.pick("Invalid notebook identifier.", "Identificador de caderno inválido.").into());
    }
    Ok(notebooks_dir(app, lang)?.join(format!("{id}.json")))
}

fn now_millis() -> u128 {
    SystemTime::now().duration_since(UNIX_EPOCH).map(|d| d.as_millis()).unwrap_or(0)
}

pub fn now_iso() -> String {
    let ms = now_millis() as i64;
    let secs = ms / 1000;
    let days = secs.div_euclid(86400);
    let rem = secs.rem_euclid(86400);
    let (y, m, d) = civil_from_days(days);
    format!(
        "{y:04}-{m:02}-{d:02}T{:02}:{:02}:{:02}.{:03}Z",
        rem / 3600,
        (rem % 3600) / 60,
        rem % 60,
        ms % 1000
    )
}

fn civil_from_days(z: i64) -> (i64, i64, i64) {
    let z = z + 719468;
    let era = z.div_euclid(146097);
    let doe = z - era * 146097;
    let yoe = (doe - doe / 1460 + doe / 36524 - doe / 146096) / 365;
    let y = yoe + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = doy - (153 * mp + 2) / 5 + 1;
    let m = if mp < 10 { mp + 3 } else { mp - 9 };
    (if m <= 2 { y + 1 } else { y }, m, d)
}

const B36: &[u8] = b"0123456789abcdefghijklmnopqrstuvwxyz";

fn to_base36(mut n: u128) -> String {
    if n == 0 {
        return "0".into();
    }
    let mut out = Vec::new();
    while n > 0 {
        out.push(B36[(n % 36) as usize]);
        n /= 36;
    }
    out.reverse();
    String::from_utf8(out).unwrap()
}

/// Cheap pseudo-random value (no extra dependency): nanoseconds + stack address + counter.
pub fn rand_u64() -> u64 {
    use std::sync::atomic::{AtomicU64, Ordering};
    static CTR: AtomicU64 = AtomicU64::new(0x9E37_79B9_7F4A_7C15);
    let c = CTR.fetch_add(0x9E37_79B9_7F4A_7C15, Ordering::Relaxed);
    let nanos = SystemTime::now().duration_since(UNIX_EPOCH).map(|d| d.subsec_nanos() as u64).unwrap_or(1);
    let mut x = c ^ nanos.rotate_left(17) ^ (std::process::id() as u64).rotate_left(40);
    x ^= x << 13;
    x ^= x >> 7;
    x ^= x << 17;
    x
}

pub fn new_id() -> String {
    let mut r = rand_u64();
    let mut suffix = String::new();
    for _ in 0..4 {
        suffix.push(B36[(r % 36) as usize] as char);
        r /= 36;
    }
    format!("{}{}", to_base36(now_millis()), suffix)
}

fn read_json(path: &Path, lang: Lang) -> Result<Value, String> {
    let raw = fs::read_to_string(path)
        .map_err(|e| tr!(lang, "Could not read the notebook: {e}", "Não consegui ler o caderno: {e}"))?;
    serde_json::from_str(&raw).map_err(|e| {
        tr!(lang, "The notebook file is corrupted: {e}", "O arquivo do caderno está corrompido: {e}")
    })
}

fn summary(v: &Value, lang: Lang) -> Value {
    json!({
        "id": v.get("id").cloned().unwrap_or(Value::Null),
        "title": v.get("title").cloned().unwrap_or(json!(lang.pick("Untitled", "Sem título"))),
        // "icon" is a name from frontend/js/icons.js; notebooks before 0.3.1 only had an "emoji"
        "icon": v.get("icon").cloned().unwrap_or(Value::Null),
        "emoji": v.get("emoji").cloned().unwrap_or(Value::Null),
        "updatedAt": v.get("updatedAt").cloned().unwrap_or(json!("")),
        "sourceCount": v.get("sources").and_then(|s| s.as_array()).map(|a| a.len()).unwrap_or(0),
        "noteCount": v.get("notes").and_then(|s| s.as_array()).map(|a| a.len()).unwrap_or(0),
    })
}

/// A new empty notebook in the v2 data model (the frontend owns its shape; see frontend/js/migrate.js).
fn empty_notebook(id: &str, title: &str, now: &str) -> Value {
    json!({
        "schema": 2,
        "id": id,
        "title": title,
        "icon": "notebook",
        "createdAt": now,
        "updatedAt": now,
        "sources": [],
        "chats": { "notebook": [], "guided": [] },
        "notes": [],
        "overview": { "summary": "", "topics": [], "questions": [] }
    })
}

#[tauri::command]
pub async fn list_notebooks(app: AppHandle) -> Result<Vec<Value>, String> {
    let lang = i18n::current(&app);
    let dir = notebooks_dir(&app, lang)?;
    let mut items = Vec::new();
    let entries = fs::read_dir(&dir)
        .map_err(|e| tr!(lang, "Could not list the notebooks: {e}", "Não consegui listar os cadernos: {e}"))?;
    for entry in entries.flatten() {
        let p = entry.path();
        if p.extension().and_then(|e| e.to_str()) != Some("json") {
            continue;
        }
        if let Ok(v) = read_json(&p, lang) {
            items.push(summary(&v, lang));
        }
    }
    items.sort_by(|a, b| {
        let ua = a["updatedAt"].as_str().unwrap_or("");
        let ub = b["updatedAt"].as_str().unwrap_or("");
        ub.cmp(ua)
    });
    Ok(items)
}

#[tauri::command]
pub async fn create_notebook(app: AppHandle, title: String) -> Result<Value, String> {
    let lang = i18n::current(&app);
    let id = new_id();
    let now = now_iso();
    let title = if title.trim().is_empty() {
        lang.pick("New notebook", "Novo caderno").to_string()
    } else {
        title.trim().to_string()
    };
    let nb = empty_notebook(&id, &title, &now);
    write_atomic(&notebook_path(&app, &id, lang)?, &nb, lang)?;
    Ok(nb)
}

#[tauri::command]
pub async fn load_notebook(app: AppHandle, id: String) -> Result<Value, String> {
    let lang = i18n::current(&app);
    let p = notebook_path(&app, &id, lang)?;
    if !p.exists() {
        return Err(lang.pick("Notebook not found.", "Caderno não encontrado.").into());
    }
    read_json(&p, lang)
}

fn write_atomic(path: &Path, v: &Value, lang: Lang) -> Result<(), String> {
    let data = serde_json::to_vec_pretty(v)
        .map_err(|e| tr!(lang, "Could not serialize the notebook: {e}", "Não consegui serializar o caderno: {e}"))?;
    let tmp = path.with_extension("json.tmp");
    fs::write(&tmp, &data)
        .map_err(|e| tr!(lang, "Could not write the notebook: {e}", "Não consegui gravar o caderno: {e}"))?;
    fs::rename(&tmp, path).map_err(|e| {
        let _ = fs::remove_file(&tmp);
        tr!(lang, "Could not finish saving the notebook: {e}", "Não consegui concluir a gravação do caderno: {e}")
    })
}

#[tauri::command]
pub async fn save_notebook(app: AppHandle, notebook: Value) -> Result<(), String> {
    let lang = i18n::current(&app);
    let id = notebook
        .get("id")
        .and_then(|v| v.as_str())
        .ok_or_else(|| lang.pick("The notebook has no identifier.", "O caderno não tem identificador."))?
        .to_string();
    write_atomic(&notebook_path(&app, &id, lang)?, &notebook, lang)
}

#[tauri::command]
pub async fn delete_notebook(app: AppHandle, id: String) -> Result<(), String> {
    let lang = i18n::current(&app);
    let p = notebook_path(&app, &id, lang)?;
    match fs::remove_file(&p) {
        Ok(_) => Ok(()),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(()),
        Err(e) => Err(tr!(lang, "Could not delete the notebook: {e}", "Não consegui apagar o caderno: {e}")),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn iso_epoch() {
        assert_eq!(civil_from_days(0), (1970, 1, 1));
        assert_eq!(civil_from_days(19723), (2024, 1, 1));
    }

    #[test]
    fn ids() {
        let id = new_id();
        assert!(valid_id(&id));
        assert!(id.len() >= 10);
    }

    #[test]
    fn empty_notebook_uses_the_v2_model() {
        let nb = empty_notebook("abc", "T", "2026-12-02T00:00:00.000Z");
        assert_eq!(nb["schema"], 2);
        assert_eq!(nb["chats"], json!({ "notebook": [], "guided": [] }));
        assert_eq!(nb["overview"], json!({ "summary": "", "topics": [], "questions": [] }));
    }

    #[test]
    fn summary_defaults_follow_the_language() {
        let s = summary(&json!({"id": "x"}), Lang::En);
        assert_eq!(s["title"], "Untitled");
        let s = summary(&json!({"id": "x", "sources": [1, 2], "notes": [1]}), Lang::PtBr);
        assert_eq!(s["title"], "Sem título");
        assert_eq!((s["sourceCount"].as_u64(), s["noteCount"].as_u64()), (Some(2), Some(1)));
    }
}
