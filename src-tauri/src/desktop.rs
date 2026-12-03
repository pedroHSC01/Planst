//! Desktop integration for the AppImage on Linux. An AppImage installs nothing, so the desktop
//! has no `.desktop` file for Planst: the dock and the app menu show a generic icon. When running
//! from an AppImage (the runtime sets `$APPIMAGE` to its path), Planst writes
//! `~/.local/share/applications/planst.desktop` and its icons, and rewrites them when the AppImage
//! moves. `TryExec` hides the entry by itself if the AppImage is deleted.
//! The .deb installs its own entry, so this does nothing outside an AppImage.

use std::fs;
use std::path::{Path, PathBuf};
use tauri::{AppHandle, Manager};

/// The desktop file and icon name. It matches the window's WM_CLASS / Wayland app id ("planst"),
/// which is how the dock links the window to this entry.
const APP_ID: &str = "planst";

const ICONS: [(&str, &[u8]); 4] = [
    ("32x32", include_bytes!("../icons/32x32.png")),
    ("128x128", include_bytes!("../icons/128x128.png")),
    ("256x256", include_bytes!("../icons/128x128@2x.png")),
    ("512x512", include_bytes!("../icons/icon.png")),
];

pub fn integrate(app: &AppHandle) {
    let Some(appimage) = std::env::var_os("APPIMAGE").map(PathBuf::from) else { return };
    if !appimage.is_file() {
        return;
    }
    let Ok(data) = app.path().data_dir() else { return };
    if let Err(e) = install(&data, &appimage) {
        eprintln!("planst: desktop integration failed: {e}");
    }
}

fn install(data: &Path, appimage: &Path) -> std::io::Result<()> {
    for (size, png) in ICONS {
        write_if_changed(&data.join(format!("icons/hicolor/{size}/apps/{APP_ID}.png")), png)?;
    }
    let entry = desktop_entry(&appimage.to_string_lossy());
    write_if_changed(&data.join(format!("applications/{APP_ID}.desktop")), entry.as_bytes())
}

fn write_if_changed(path: &Path, content: &[u8]) -> std::io::Result<()> {
    if fs::read(path).is_ok_and(|old| old == content) {
        return Ok(());
    }
    if let Some(dir) = path.parent() {
        fs::create_dir_all(dir)?;
    }
    let tmp = path.with_extension("tmp");
    fs::write(&tmp, content)?;
    fs::rename(&tmp, path)
}

/// Quotes a path for the Exec key (Desktop Entry spec: inside double quotes, `"`, `` ` ``, `$` and
/// `\` are escaped with a backslash; `%` is doubled because it starts a field code).
fn exec_quote(path: &str) -> String {
    let mut out = String::from("\"");
    for c in path.chars() {
        match c {
            '"' | '`' | '$' | '\\' => {
                out.push('\\');
                out.push(c);
            }
            '%' => out.push_str("%%"),
            _ => out.push(c),
        }
    }
    out.push('"');
    out
}

/// Escapes a string value (`\` and line breaks) for keys such as TryExec.
fn value_escape(s: &str) -> String {
    s.replace('\\', "\\\\").replace('\n', "\\n").replace('\t', "\\t").replace('\r', "\\r")
}

fn desktop_entry(appimage: &str) -> String {
    // The Exec key is a string value too, so its quoted form gets the string escaping on top.
    let exec = value_escape(&exec_quote(appimage));
    format!(
        "[Desktop Entry]\n\
         Type=Application\n\
         Name=Planst\n\
         GenericName=Study notebook\n\
         GenericName[pt_BR]=Caderno de estudos\n\
         Comment=Study from your own sources with AI: chat, flashcards, quizzes and a tutor\n\
         Comment[pt_BR]=Estude pelas suas fontes com IA: chat, flashcards, quizzes e um tutor\n\
         Exec={exec}\n\
         TryExec={tryexec}\n\
         Icon={APP_ID}\n\
         Terminal=false\n\
         Categories=Education;\n\
         Keywords=study;notebook;flashcards;quiz;estudo;caderno;\n\
         StartupWMClass={APP_ID}\n\
         StartupNotify=true\n",
        tryexec = value_escape(appimage),
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn quotes_exec_paths() {
        assert_eq!(exec_quote("/home/pepo/Apps/Planst.AppImage"), "\"/home/pepo/Apps/Planst.AppImage\"");
        assert_eq!(exec_quote("/home/p/My Apps/a\"b$c`d\\e%f"), "\"/home/p/My Apps/a\\\"b\\$c\\`d\\\\e%%f\"");
    }

    #[test]
    fn entry_points_at_the_appimage() {
        let e = desktop_entry("/home/pepo/Downloads/Planst_0.2.0_amd64.AppImage");
        assert!(e.starts_with("[Desktop Entry]\n"));
        assert!(e.contains("\nExec=\"/home/pepo/Downloads/Planst_0.2.0_amd64.AppImage\"\n"));
        assert!(e.contains("\nTryExec=/home/pepo/Downloads/Planst_0.2.0_amd64.AppImage\n"));
        assert!(e.contains("\nIcon=planst\n"));
        assert!(e.contains("\nStartupWMClass=planst\n"));
        // backslashes in Exec are escaped twice: once for the quoting, once for the string value
        assert!(desktop_entry("/a\\b").contains("\nExec=\"/a\\\\\\\\b\"\n"));
    }

    #[test]
    fn installs_and_updates_files() {
        let dir = std::env::temp_dir().join(format!("planst-desktop-test-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        install(&dir, Path::new("/opt/Planst.AppImage")).unwrap();
        let desktop = dir.join("applications/planst.desktop");
        assert!(fs::read_to_string(&desktop).unwrap().contains("Exec=\"/opt/Planst.AppImage\""));
        for size in ["32x32", "128x128", "256x256", "512x512"] {
            assert!(dir.join(format!("icons/hicolor/{size}/apps/planst.png")).is_file());
        }
        install(&dir, Path::new("/home/p/Planst.AppImage")).unwrap();
        assert!(fs::read_to_string(&desktop).unwrap().contains("Exec=\"/home/p/Planst.AppImage\""));
        assert!(!dir.join("applications/planst.tmp").exists());
        fs::remove_dir_all(&dir).unwrap();
    }
}
