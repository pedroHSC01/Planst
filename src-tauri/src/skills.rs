//! User copy of the skill files, so people can edit the prompts of the installed app and keep
//! their edits across updates.
//!
//! Folder: `<data dir>/skills/` (Linux: `~/.local/share/br.pepo.estudario/skills/`,
//! Windows: `%APPDATA%\\br.pepo.estudario\\skills\\`).
//! Every time the app starts, the frontend sends the skill files bundled with this version and
//! `skills_sync` reconciles them with the user's folder, like a package manager does with
//! configuration files:
//!
//! - a file the user never touched follows the app: it is replaced by the new bundled version;
//! - a file the user edited is kept as it is; when the bundled version changed, the new one is
//!   written next to it as `<name>.new.md` and the file is reported as a conflict (once);
//! - a deleted file comes back with the bundled version (deleting = restoring the default).
//!
//! `.base/` keeps the bundled version each user file was last synced with; comparing the user
//! file with it is how an edit is told apart from an untouched file.

use serde::Serialize;
use std::collections::BTreeMap;
use std::fs;
use std::io;
use std::path::{Path, PathBuf};
use tauri::AppHandle;

use crate::i18n::{self, Lang};
use crate::storage::data_dir;
use crate::tr;

const BASE_DIR: &str = ".base";

const README: &str = "\
# Planst skills / Skills do Planst

EN: These are the prompts Planst sends to the AI. Edit any `.md` file here and restart the app.
- Files you edit are kept when Planst updates. If an update changes a file you edited, the new
  version is saved next to it as `<name>.new.md`, so you can compare and merge by hand.
- Delete a file to go back to the default version.
- Keep the JSON keys, the citation format `[F1, p. 3]` and the ```path / ```followups blocks:
  the app reads them. The full guide is in the repository: frontend/skills/README.md.

PT-BR: Estes são os prompts que o Planst manda para a IA. Edite qualquer arquivo `.md` daqui e
reinicie o app.
- O que você editar é mantido quando o Planst atualiza. Se uma atualização mudar um arquivo que
  você editou, a versão nova fica ao lado como `<nome>.new.md`, para você comparar e juntar.
- Apague um arquivo para voltar à versão padrão.
- Mantenha as chaves do JSON, o formato de citação `[F1, p. 3]` e os blocos ```path / ```followups:
  o app lê esses formatos. O guia completo está no repositório: frontend/skills/README.md.
";

#[derive(Serialize, Debug, Default, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct SyncResult {
    /// path (without `.md`) → the content the app must use
    pub files: BTreeMap<String, String>,
    /// edited files whose bundled version changed in this sync
    pub conflicts: Vec<String>,
    /// files the user has edited (kept instead of the bundled version)
    pub edited: Vec<String>,
}

/// Accepts only paths like `guided-study/tutor`: lowercase segments, no `..`, no absolute paths.
fn valid_path(p: &str) -> bool {
    !p.is_empty()
        && p.len() <= 128
        && p.split('/').all(|seg| {
            !seg.is_empty()
                && !seg.starts_with('.')
                && seg.chars().all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-' || c == '_')
        })
}

fn read(path: &Path) -> Option<String> {
    fs::read_to_string(path).ok().map(|s| s.replace("\r\n", "\n"))
}

fn write(path: &Path, content: &str) -> io::Result<()> {
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent)?;
    }
    let tmp = path.with_extension("md.tmp");
    fs::write(&tmp, content)?;
    fs::rename(&tmp, path)
}

fn remove_if_exists(path: &Path) -> io::Result<()> {
    match fs::remove_file(path) {
        Err(e) if e.kind() != io::ErrorKind::NotFound => Err(e),
        _ => Ok(()),
    }
}

/// The reconciliation itself, on a plain folder (tested without Tauri).
pub fn sync_dir(dir: &Path, bundled: &BTreeMap<String, String>) -> io::Result<SyncResult> {
    fs::create_dir_all(dir)?;
    write(&dir.join("README.md"), README)?;
    let mut out = SyncResult::default();
    for (path, new) in bundled {
        if !valid_path(path) {
            continue;
        }
        let user_file = dir.join(format!("{path}.md"));
        let base_file = dir.join(BASE_DIR).join(format!("{path}.md"));
        let new_file = dir.join(format!("{path}.new.md"));
        let new = new.replace("\r\n", "\n");
        let effective = match (read(&user_file), read(&base_file)) {
            // missing (first run, or deleted to restore the default)
            (None, _) => {
                write(&user_file, &new)?;
                write(&base_file, &new)?;
                remove_if_exists(&new_file)?;
                new
            }
            // untouched: follow the bundled version
            (Some(user), Some(base)) if user == base => {
                if new != base {
                    write(&user_file, &new)?;
                    write(&base_file, &new)?;
                }
                remove_if_exists(&new_file)?;
                new
            }
            // edited, but identical to the new default: nothing to keep apart
            (Some(user), _) if user == new => {
                write(&base_file, &new)?;
                remove_if_exists(&new_file)?;
                new
            }
            // edited: keep it; offer the new default next to it when it changed
            (Some(user), base) => {
                if base.as_deref() != Some(new.as_str()) {
                    write(&new_file, &new)?;
                    write(&base_file, &new)?;
                    out.conflicts.push(path.clone());
                }
                out.edited.push(path.clone());
                user
            }
        };
        out.files.insert(path.clone(), effective);
    }
    Ok(out)
}

fn skills_dir(app: &AppHandle, lang: Lang) -> Result<PathBuf, String> {
    Ok(data_dir(app, lang)?.join("skills"))
}

/// Reconciles the bundled skill files with the user's folder and returns what to use.
#[tauri::command]
pub async fn skills_sync(app: AppHandle, bundled: BTreeMap<String, String>) -> Result<SyncResult, String> {
    let lang = i18n::current(&app);
    let dir = skills_dir(&app, lang)?;
    sync_dir(&dir, &bundled).map_err(|e| {
        tr!(lang, "Could not sync the skills folder: {e}", "Não consegui sincronizar a pasta de skills: {e}")
    })
}

/// Opens the user's skills folder in the file manager. Returns its path.
#[tauri::command]
pub async fn skills_open_folder(app: AppHandle) -> Result<String, String> {
    let lang = i18n::current(&app);
    let dir = skills_dir(&app, lang)?;
    fs::create_dir_all(&dir)
        .map_err(|e| tr!(lang, "Could not create the skills folder: {e}", "Não consegui criar a pasta de skills: {e}"))?;
    let opener = if cfg!(windows) { "explorer" } else if cfg!(target_os = "macos") { "open" } else { "xdg-open" };
    std::process::Command::new(opener).arg(&dir).spawn().map_err(|e| {
        tr!(lang, "Could not open the folder ({e}). It is at {}", "Não consegui abrir a pasta ({e}). Ela fica em {}", dir.display())
    })?;
    Ok(dir.display().to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn temp_dir(name: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!("planst-skills-test-{name}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        dir
    }

    fn bundle(pairs: &[(&str, &str)]) -> BTreeMap<String, String> {
        pairs.iter().map(|(k, v)| (k.to_string(), v.to_string())).collect()
    }

    #[test]
    fn first_run_copies_the_bundled_files() {
        let dir = temp_dir("first");
        let r = sync_dir(&dir, &bundle(&[("guided-study/tutor", "v1")])).unwrap();
        assert_eq!(r.files["guided-study/tutor"], "v1");
        assert!(r.conflicts.is_empty() && r.edited.is_empty());
        assert_eq!(read(&dir.join("guided-study/tutor.md")).unwrap(), "v1");
        assert!(dir.join("README.md").exists());
    }

    #[test]
    fn untouched_files_follow_updates() {
        let dir = temp_dir("untouched");
        sync_dir(&dir, &bundle(&[("a/b", "v1")])).unwrap();
        let r = sync_dir(&dir, &bundle(&[("a/b", "v2")])).unwrap();
        assert_eq!(r.files["a/b"], "v2");
        assert_eq!(read(&dir.join("a/b.md")).unwrap(), "v2");
        assert!(r.conflicts.is_empty());
    }

    #[test]
    fn edited_files_survive_updates_and_get_a_new_copy_once() {
        let dir = temp_dir("edited");
        sync_dir(&dir, &bundle(&[("a/b", "v1")])).unwrap();
        fs::write(dir.join("a/b.md"), "mine").unwrap();

        // same bundled version: the edit is used, no conflict
        let r = sync_dir(&dir, &bundle(&[("a/b", "v1")])).unwrap();
        assert_eq!(r.files["a/b"], "mine");
        assert_eq!(r.edited, vec!["a/b"]);
        assert!(r.conflicts.is_empty());

        // update: edit kept, new version beside it, reported once
        let r = sync_dir(&dir, &bundle(&[("a/b", "v2")])).unwrap();
        assert_eq!(r.files["a/b"], "mine");
        assert_eq!(r.conflicts, vec!["a/b"]);
        assert_eq!(read(&dir.join("a/b.new.md")).unwrap(), "v2");
        let r = sync_dir(&dir, &bundle(&[("a/b", "v2")])).unwrap();
        assert!(r.conflicts.is_empty());
        assert_eq!(r.files["a/b"], "mine");
    }

    #[test]
    fn deleting_a_file_restores_the_default() {
        let dir = temp_dir("deleted");
        sync_dir(&dir, &bundle(&[("a/b", "v1")])).unwrap();
        fs::write(dir.join("a/b.md"), "mine").unwrap();
        sync_dir(&dir, &bundle(&[("a/b", "v2")])).unwrap();
        fs::remove_file(dir.join("a/b.md")).unwrap();
        let r = sync_dir(&dir, &bundle(&[("a/b", "v2")])).unwrap();
        assert_eq!(r.files["a/b"], "v2");
        assert!(!dir.join("a/b.new.md").exists());
        assert!(r.edited.is_empty());
    }

    #[test]
    fn edit_equal_to_the_new_default_is_no_longer_an_edit() {
        let dir = temp_dir("converged");
        sync_dir(&dir, &bundle(&[("a/b", "v1")])).unwrap();
        fs::write(dir.join("a/b.md"), "v2").unwrap();
        let r = sync_dir(&dir, &bundle(&[("a/b", "v2")])).unwrap();
        assert!(r.edited.is_empty() && r.conflicts.is_empty());
        fs::write(dir.join("a/b.md"), "v2").unwrap();
        let r = sync_dir(&dir, &bundle(&[("a/b", "v3")])).unwrap();
        assert_eq!(r.files["a/b"], "v3", "an untouched file follows the next update");
    }

    #[test]
    fn rejects_paths_outside_the_folder() {
        let dir = temp_dir("paths");
        let r = sync_dir(&dir, &bundle(&[("../evil", "x"), ("/etc/passwd", "x"), ("a/.base/b", "x"), ("ok/file", "y")])).unwrap();
        assert_eq!(r.files.keys().collect::<Vec<_>>(), vec!["ok/file"]);
        assert!(!dir.parent().unwrap().join("evil.md").exists());
    }
}
