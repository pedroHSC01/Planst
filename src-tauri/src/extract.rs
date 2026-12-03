use serde_json::{json, Value};
use std::path::Path;
use tauri::AppHandle;
use tauri_plugin_dialog::DialogExt;

use crate::i18n::{self, Lang};
use crate::tr;

#[tauri::command]
pub async fn pick_source_files(app: AppHandle) -> Result<Vec<String>, String> {
    let lang = i18n::current(&app);
    let picked = tauri::async_runtime::spawn_blocking(move || {
        app.dialog()
            .file()
            .set_title(lang.pick("Add sources", "Adicionar fontes"))
            .add_filter(
                lang.pick("Study sources", "Fontes de estudo"),
                &["pdf", "txt", "md", "markdown", "csv", "json", "html", "srt", "vtt"],
            )
            .blocking_pick_files()
    })
    .await
    .map_err(|e| tr!(lang, "Could not open the file picker: {e}", "Falha ao abrir o seletor de arquivos: {e}"))?;
    let mut out = Vec::new();
    for f in picked.unwrap_or_default() {
        if let Ok(p) = f.into_path() {
            out.push(p.to_string_lossy().to_string());
        }
    }
    Ok(out)
}

#[tauri::command]
pub async fn save_text_file(app: AppHandle, default_name: String, content: String) -> Result<Option<String>, String> {
    let lang = i18n::current(&app);
    let chosen = tauri::async_runtime::spawn_blocking(move || {
        app.dialog()
            .file()
            .set_title(lang.pick("Save file", "Salvar arquivo"))
            .set_file_name(default_name)
            .blocking_save_file()
    })
    .await
    .map_err(|e| tr!(lang, "Could not open the save dialog: {e}", "Falha ao abrir o diálogo de salvar: {e}"))?;
    let Some(fp) = chosen else { return Ok(None) };
    let path = fp.into_path().map_err(|e| tr!(lang, "Invalid path: {e}", "Caminho inválido: {e}"))?;
    std::fs::write(&path, content)
        .map_err(|e| tr!(lang, "Could not save the file: {e}", "Não consegui salvar o arquivo: {e}"))?;
    Ok(Some(path.to_string_lossy().to_string()))
}

/// Joins the pages with `[[page N]]` markers (the frontend also accepts the old Portuguese marker).
pub fn join_pages(pages: &[String]) -> String {
    let mut out = String::new();
    for (i, p) in pages.iter().enumerate() {
        if i > 0 {
            out.push_str("\n\n");
        }
        out.push_str(&format!("[[page {}]]\n\n{}", i + 1, p.trim()));
    }
    out
}

/// Splits the pdftotext output (pages separated by \f), dropping the empty trailing pieces.
pub fn split_pdftotext(raw: &str) -> Vec<String> {
    let mut pages: Vec<String> = raw.split('\u{c}').map(|s| s.to_string()).collect();
    while pages.last().map(|p| p.trim().is_empty()).unwrap_or(false) {
        pages.pop();
    }
    pages
}

pub(crate) fn pdf_pages(path: &str, lang: Lang) -> Result<Vec<String>, String> {
    let mut pdftotext = std::process::Command::new("pdftotext");
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        pdftotext.creation_flags(0x0800_0000); // CREATE_NO_WINDOW: no console window flashing up
    }
    let via_cli = pdftotext
        .args(["-layout", path, "-"])
        .output()
        .ok()
        .filter(|o| o.status.success())
        .map(|o| split_pdftotext(&String::from_utf8_lossy(&o.stdout)))
        .filter(|p| p.iter().any(|s| !s.trim().is_empty()));
    if let Some(p) = via_cli {
        return Ok(p);
    }
    let path = path.to_string();
    let r = std::panic::catch_unwind(move || pdf_extract::extract_text_by_pages(&path));
    match r {
        Ok(Ok(pages)) => Ok(pages),
        Ok(Err(e)) => Err(tr!(lang, "Could not read this PDF: {e}", "Não consegui ler este PDF: {e}")),
        Err(_) => Err(lang
            .pick(
                "Could not read this PDF (damaged file or unusual format).",
                "Não consegui ler este PDF (arquivo danificado ou formato incomum).",
            )
            .into()),
    }
}

#[tauri::command]
pub async fn extract_text(app: AppHandle, path: String) -> Result<Value, String> {
    let lang = i18n::current(&app);
    tauri::async_runtime::spawn_blocking(move || extract_sync(&path, lang))
        .await
        .map_err(|e| tr!(lang, "Could not extract the text: {e}", "Falha ao extrair o texto: {e}"))?
}

fn extract_sync(path: &str, lang: Lang) -> Result<Value, String> {
    let p = Path::new(path);
    let title = p
        .file_name()
        .map(|n| n.to_string_lossy().to_string())
        .unwrap_or_else(|| lang.pick("Untitled", "Sem título").into());
    let ext = p.extension().map(|e| e.to_string_lossy().to_lowercase()).unwrap_or_default();
    let (kind, text) = if ext == "pdf" {
        let pages = pdf_pages(path, lang)?;
        if pages.iter().all(|s| s.trim().is_empty()) {
            return Err(lang
                .pick(
                    "No text found in this PDF; it may be scanned (an image).",
                    "Não encontrei texto neste PDF; ele pode ser escaneado (imagem).",
                )
                .into());
        }
        ("pdf", join_pages(&pages))
    } else {
        let bytes = std::fs::read(p)
            .map_err(|e| tr!(lang, "Could not read the file: {e}", "Não consegui ler o arquivo: {e}"))?;
        let text = String::from_utf8_lossy(&bytes).to_string();
        if text.trim().is_empty() {
            return Err(lang.pick("The file is empty.", "O arquivo está vazio.").into());
        }
        (if ext == "md" || ext == "markdown" { "md" } else { "text" }, text)
    };
    let chars = text.chars().count();
    Ok(json!({ "title": title, "kind": kind, "text": text, "chars": chars }))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pages_are_joined_with_page_markers() {
        let pages = split_pdftotext("one\n\u{c}two\n\u{c}");
        assert_eq!(pages.len(), 2);
        assert_eq!(join_pages(&pages), "[[page 1]]\n\none\n\n[[page 2]]\n\ntwo");
    }

    #[test]
    fn empty_file_error_is_bilingual() {
        let dir = std::env::temp_dir().join(format!("planst-test-{:x}", crate::storage::rand_u64()));
        std::fs::create_dir_all(&dir).unwrap();
        let file = dir.join("empty.txt");
        std::fs::write(&file, "  \n").unwrap();
        let path = file.to_string_lossy().to_string();
        assert_eq!(extract_sync(&path, Lang::En).unwrap_err(), "The file is empty.");
        assert_eq!(extract_sync(&path, Lang::PtBr).unwrap_err(), "O arquivo está vazio.");
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn plain_text_is_extracted() {
        let dir = std::env::temp_dir().join(format!("planst-test-{:x}", crate::storage::rand_u64()));
        std::fs::create_dir_all(&dir).unwrap();
        let file = dir.join("notes.md");
        std::fs::write(&file, "# Title").unwrap();
        let v = extract_sync(&file.to_string_lossy(), Lang::En).unwrap();
        assert_eq!((v["title"].as_str(), v["kind"].as_str(), v["chars"].as_u64()), (Some("notes.md"), Some("md"), Some(7)));
        let _ = std::fs::remove_dir_all(&dir);
    }
}
