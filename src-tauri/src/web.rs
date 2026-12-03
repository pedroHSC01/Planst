//! Web pages: a URL as a source (`fetch_url`), a quick look at a link for the auxiliary
//! materials (`link_preview`) and opening a link in the default browser (`open_url`).
//!
//! Everything is fetched here, in Rust: the webview's CSP does not allow the frontend to reach
//! other sites.
use futures_util::StreamExt;
use reqwest::header::{ACCEPT, CONTENT_TYPE, USER_AGENT};
use reqwest::Url;
use scraper::{ElementRef, Html, Node, Selector};
use serde_json::{json, Value};
use std::time::Duration;
use tauri::AppHandle;

use crate::i18n::{self, Lang};
use crate::tr;

/// Largest page or PDF accepted as a source.
const SOURCE_CAP: usize = 25 * 1024 * 1024;
/// How much of a page `link_preview` reads: the title and meta tags are at the top.
const PREVIEW_CAP: usize = 512 * 1024;
/// Below this, a page is most likely built by JavaScript and has nothing to study from.
const MIN_TEXT: usize = 200;
const UA: &str = concat!("Mozilla/5.0 (compatible; Planst/", env!("CARGO_PKG_VERSION"), ")");

/// Accepts "https://…", "http://…" and a bare "example.com/page" (taken as https).
pub fn parse_url(input: &str, lang: Lang) -> Result<Url, String> {
    let s = input.trim();
    let invalid = || lang.pick("This doesn't look like a web address.", "Isso não parece um endereço da web.").to_string();
    if s.is_empty() || s.chars().any(char::is_whitespace) {
        return Err(invalid());
    }
    let with_scheme = if s.contains("://") { s.to_string() } else { format!("https://{s}") };
    let url = Url::parse(&with_scheme).map_err(|_| invalid())?;
    if !matches!(url.scheme(), "http" | "https") {
        return Err(lang.pick("Only http and https links are supported.", "Só links http e https são aceitos.").into());
    }
    match url.host_str() {
        Some(h) if h.contains('.') || h == "localhost" => Ok(url),
        _ => Err(invalid()),
    }
}

/// YouTube, Vimeo and friends: a video page has no text to study, so it can't be a source.
pub fn is_video_url(url: &Url) -> bool {
    let host = url.host_str().unwrap_or("").trim_start_matches("www.").trim_start_matches("m.");
    ["youtube.com", "youtu.be", "vimeo.com", "dailymotion.com", "youtube-nocookie.com"]
        .iter()
        .any(|v| host == *v || host.ends_with(&format!(".{v}")))
}

struct Download {
    bytes: Vec<u8>,
    content_type: String,
    url: Url,
}

async fn download(url: &Url, cap: usize, truncate: bool, lang: Lang) -> Result<Download, String> {
    let client = reqwest::Client::builder()
        .connect_timeout(Duration::from_secs(15))
        .timeout(Duration::from_secs(60))
        .build()
        .map_err(|e| tr!(lang, "Could not prepare the connection: {e}", "Não consegui preparar a conexão: {e}"))?;
    let resp = client
        .get(url.clone())
        .header(USER_AGENT, UA)
        .header(ACCEPT, "text/html,application/xhtml+xml,application/pdf;q=0.9,text/plain;q=0.8,*/*;q=0.5")
        .send()
        .await
        .map_err(|e| tr!(lang, "Could not reach the site: {e}", "Não consegui acessar o site: {e}"))?;
    let status = resp.status();
    if !status.is_success() {
        return Err(tr!(lang, "The site answered with an error ({status}).", "O site respondeu com um erro ({status})."));
    }
    let final_url = resp.url().clone();
    let content_type = resp
        .headers()
        .get(CONTENT_TYPE)
        .and_then(|v| v.to_str().ok())
        .unwrap_or("")
        .to_ascii_lowercase();
    let too_big = || tr!(lang, "The page is too big (over {} MB).", "A página é grande demais (mais de {} MB).", cap / (1024 * 1024));
    if !truncate && resp.content_length().is_some_and(|n| n as usize > cap) {
        return Err(too_big());
    }
    let mut bytes = Vec::new();
    let mut stream = resp.bytes_stream();
    while let Some(chunk) = stream.next().await {
        let chunk = chunk.map_err(|e| tr!(lang, "The download stopped: {e}", "O download foi interrompido: {e}"))?;
        bytes.extend_from_slice(&chunk);
        if bytes.len() > cap {
            if truncate {
                bytes.truncate(cap);
                break;
            }
            return Err(too_big());
        }
    }
    Ok(Download { bytes, content_type, url: final_url })
}

#[derive(Debug, PartialEq)]
enum Kind {
    Html,
    Pdf,
    Text,
}

fn kind_of(d: &Download) -> Option<Kind> {
    let ct = d.content_type.as_str();
    let head = String::from_utf8_lossy(&d.bytes[..d.bytes.len().min(1024)]).to_ascii_lowercase();
    if ct.contains("pdf") || d.bytes.starts_with(b"%PDF") {
        Some(Kind::Pdf)
    } else if ct.contains("html") || head.contains("<html") || head.contains("<!doctype html") {
        Some(Kind::Html)
    } else if ct.starts_with("text/") || ct.contains("json") || ct.contains("xml") || (ct.is_empty() && std::str::from_utf8(&d.bytes).is_ok()) {
        Some(Kind::Text)
    } else {
        None
    }
}

/// Decodes with the charset from the Content-Type or a <meta charset>, UTF-8 otherwise.
fn decode(bytes: &[u8], content_type: &str) -> String {
    let from_header = content_type.split(';').find_map(|p| p.trim().strip_prefix("charset=").map(|c| c.trim_matches('"').to_string()));
    let from_meta = || {
        let head = String::from_utf8_lossy(&bytes[..bytes.len().min(4096)]).to_ascii_lowercase();
        let i = head.find("charset=")? + "charset=".len();
        let rest = head[i..].trim_start_matches(['"', '\'']);
        let end = rest.find(|c: char| !(c.is_ascii_alphanumeric() || c == '-' || c == '_')).unwrap_or(rest.len());
        Some(rest[..end].to_string())
    };
    let label = from_header.or_else(from_meta).unwrap_or_default();
    let enc = encoding_rs::Encoding::for_label(label.as_bytes()).unwrap_or(encoding_rs::UTF_8);
    enc.decode(bytes).0.into_owned()
}

/// Elements whose text is not part of the content: menus, scripts, forms…
const SKIP: &[&str] = &[
    "script", "style", "noscript", "template", "nav", "header", "footer", "aside", "form", "button", "select",
    "svg", "canvas", "iframe", "object", "embed", "img", "picture", "video", "audio", "map", "dialog", "head",
];
const BLOCKS: &[&str] = &[
    "p", "div", "section", "article", "main", "blockquote", "ul", "ol", "dl", "dt", "dd", "table", "thead", "tbody",
    "figure", "figcaption", "address", "details", "summary", "hr", "center", "body",
];

struct Writer {
    out: String,
    space: bool,
}

impl Writer {
    fn breaks(&mut self, n: usize) {
        while self.out.ends_with(' ') {
            self.out.pop();
        }
        self.space = false;
        if self.out.is_empty() {
            return;
        }
        let have = self.out.chars().rev().take_while(|c| *c == '\n').count();
        for _ in have..n {
            self.out.push('\n');
        }
    }
    fn text(&mut self, s: &str, pre: bool) {
        if pre {
            self.out.push_str(s);
            return;
        }
        for c in s.chars() {
            if c.is_whitespace() {
                self.space = true;
                continue;
            }
            if self.space && !self.out.is_empty() && !self.out.ends_with(['\n', ' ']) {
                self.out.push(' ');
            }
            self.space = false;
            self.out.push(c);
        }
    }
}

fn walk(el: ElementRef, w: &mut Writer, pre: bool) {
    for child in el.children() {
        match child.value() {
            Node::Text(t) => w.text(t, pre),
            Node::Element(e) => {
                let Some(child_el) = ElementRef::wrap(child) else { continue };
                let name = e.name();
                if SKIP.contains(&name) || e.attr("hidden").is_some() || e.attr("aria-hidden") == Some("true") {
                    continue;
                }
                match name {
                    "br" => w.breaks(1),
                    "h1" | "h2" | "h3" | "h4" | "h5" | "h6" => {
                        w.breaks(2);
                        let level = name[1..].parse::<usize>().unwrap_or(2);
                        w.out.push_str(&"#".repeat(level));
                        w.out.push(' ');
                        walk(child_el, w, pre);
                        w.breaks(2);
                    }
                    "li" => {
                        w.breaks(1);
                        w.out.push_str("- ");
                        walk(child_el, w, pre);
                        w.breaks(1);
                    }
                    "tr" => {
                        w.breaks(1);
                        walk(child_el, w, pre);
                        w.breaks(1);
                    }
                    "td" | "th" => {
                        if !w.out.ends_with('\n') && !w.out.is_empty() {
                            w.out.push_str(" | ");
                            w.space = false;
                        }
                        walk(child_el, w, pre);
                    }
                    "pre" => {
                        w.breaks(2);
                        walk(child_el, w, true);
                        w.breaks(2);
                    }
                    _ if BLOCKS.contains(&name) => {
                        w.breaks(2);
                        walk(child_el, w, pre);
                        w.breaks(2);
                    }
                    _ => walk(child_el, w, pre),
                }
            }
            _ => {}
        }
    }
}

fn to_text(el: ElementRef) -> String {
    let mut w = Writer { out: String::new(), space: false };
    walk(el, &mut w, false);
    let mut out = String::new();
    let mut blank = 0;
    for line in w.out.lines() {
        let line = line.trim_end();
        if line.trim().is_empty() {
            blank += 1;
            continue;
        }
        if !out.is_empty() {
            out.push_str(if blank > 0 { "\n\n" } else { "\n" });
        }
        blank = 0;
        out.push_str(line);
    }
    out
}

fn sel(s: &str) -> Selector {
    Selector::parse(s).expect("valid selector")
}

fn meta(doc: &Html, keys: &[&str]) -> Option<String> {
    keys.iter().find_map(|k| {
        doc.select(&sel(&format!("meta[property=\"{k}\"], meta[name=\"{k}\"]")))
            .find_map(|m| m.value().attr("content"))
            .map(|c| c.split_whitespace().collect::<Vec<_>>().join(" "))
            .filter(|c| !c.is_empty())
    })
}

fn first_text(doc: &Html, selector: &str) -> Option<String> {
    doc.select(&sel(selector))
        .map(|e| e.text().collect::<String>().split_whitespace().collect::<Vec<_>>().join(" "))
        .find(|t| !t.is_empty())
}

/// The page title: og:title, then <title>, then the first <h1>.
fn page_title(doc: &Html) -> Option<String> {
    meta(doc, &["og:title", "twitter:title"])
        .or_else(|| first_text(doc, "title"))
        .or_else(|| first_text(doc, "h1"))
        .map(|t| t.chars().take(160).collect())
}

/// Title and main text of an HTML page. The main text comes from <article> or <main> when
/// they hold most of the content, otherwise from the whole <body> minus menus and footers.
pub fn html_to_page(html: &str) -> (Option<String>, String) {
    let doc = Html::parse_document(html);
    let title = page_title(&doc);
    let body = doc.select(&sel("body")).next().unwrap_or_else(|| doc.root_element());
    let full = to_text(body);
    let main = ["article", "main", "[role=main]"]
        .iter()
        .flat_map(|s| doc.select(&sel(s)).map(to_text).collect::<Vec<_>>())
        .max_by_key(|t| t.chars().count())
        .filter(|t| t.chars().count() >= 400 && t.chars().count() * 3 >= full.chars().count());
    (title, main.unwrap_or(full))
}

fn host_title(url: &Url) -> String {
    url.host_str().unwrap_or("").trim_start_matches("www.").to_string()
}

/// "youtube.com/watch?v=abc": the address without the scheme, for a link whose page can't be read.
fn address_title(url: &Url) -> String {
    let s = url.as_str().split_once("://").map(|(_, rest)| rest).unwrap_or(url.as_str());
    let s = s.trim_start_matches("www.").trim_end_matches('/');
    if s.chars().count() > 80 { format!("{}…", s.chars().take(79).collect::<String>()) } else { s.to_string() }
}

/// A title from the last part of the path ("intro-biologia.pdf"), or the site's name.
fn path_title(url: &Url) -> String {
    url.path_segments()
        .and_then(|mut s| s.next_back().map(str::to_string))
        .filter(|s| !s.is_empty())
        .map(|s| s.replace("%20", " "))
        .unwrap_or_else(|| host_title(url))
}

fn pdf_text(bytes: &[u8], lang: Lang) -> Result<String, String> {
    let path = std::env::temp_dir().join(format!("planst-web-{:x}.pdf", crate::storage::rand_u64()));
    std::fs::write(&path, bytes).map_err(|e| tr!(lang, "Could not save the PDF: {e}", "Não consegui salvar o PDF: {e}"))?;
    let pages = crate::extract::pdf_pages(&path.to_string_lossy(), lang);
    let _ = std::fs::remove_file(&path);
    let pages = pages?;
    if pages.iter().all(|s| s.trim().is_empty()) {
        return Err(lang
            .pick(
                "No text found in this PDF; it may be scanned (an image).",
                "Não encontrei texto neste PDF; ele pode ser escaneado (imagem).",
            )
            .into());
    }
    Ok(crate::extract::join_pages(&pages))
}

/// Downloads a page or a PDF and returns it as a source: {title, kind, text, chars, url}.
#[tauri::command]
pub async fn fetch_url(app: AppHandle, url: String) -> Result<Value, String> {
    let lang = i18n::current(&app);
    let url = parse_url(&url, lang)?;
    if is_video_url(&url) {
        return Err(lang
            .pick(
                "Videos have no text to study from, so they can't be a source. Add it to the auxiliary materials instead.",
                "Vídeos não têm texto para estudar, então não podem virar fonte. Adicione aos materiais auxiliares.",
            )
            .into());
    }
    let d = download(&url, SOURCE_CAP, false, lang).await?;
    let final_url = d.url.to_string();
    let (kind, title, text) = match kind_of(&d) {
        Some(Kind::Pdf) => {
            let bytes = d.bytes;
            let text = tauri::async_runtime::spawn_blocking(move || pdf_text(&bytes, lang))
                .await
                .map_err(|e| tr!(lang, "Could not read the PDF: {e}", "Falha ao ler o PDF: {e}"))??;
            ("pdf", path_title(&d.url), text)
        }
        Some(Kind::Html) => {
            let html = decode(&d.bytes, &d.content_type);
            let (title, text) = html_to_page(&html);
            if text.chars().count() < MIN_TEXT {
                return Err(lang
                    .pick(
                        "This page has almost no readable text (it may be built with JavaScript or need a login). Try copying the text and using \"Paste text\".",
                        "Esta página quase não tem texto legível (talvez seja montada por JavaScript ou peça login). Tente copiar o texto e usar \"Colar texto\".",
                    )
                    .into());
            }
            ("web", title.unwrap_or_else(|| host_title(&d.url)), text)
        }
        Some(Kind::Text) => {
            let text = decode(&d.bytes, &d.content_type);
            if text.trim().is_empty() {
                return Err(lang.pick("The page is empty.", "A página está vazia.").into());
            }
            ("web", path_title(&d.url), text)
        }
        None => {
            return Err(lang
                .pick(
                    "This link isn't a page, a PDF or a text file.",
                    "Este link não é uma página, um PDF nem um arquivo de texto.",
                )
                .into())
        }
    };
    let chars = text.chars().count();
    Ok(json!({ "title": title, "kind": kind, "text": text, "chars": chars, "url": final_url }))
}

/// A quick look at a link for the auxiliary materials: {title, site, kind: "video" | "page", url}.
/// Never fails on a site that refuses or is offline: it falls back to the address itself.
#[tauri::command]
pub async fn link_preview(app: AppHandle, url: String) -> Result<Value, String> {
    let lang = i18n::current(&app);
    let url = parse_url(&url, lang)?;
    let mut kind = if is_video_url(&url) { "video" } else { "page" };
    let mut title = None;
    let mut site = None;
    let mut final_url = url.clone();
    if let Ok(d) = download(&url, PREVIEW_CAP, true, lang).await {
        final_url = d.url.clone();
        match kind_of(&d) {
            Some(Kind::Html) => {
                let doc = Html::parse_document(&decode(&d.bytes, &d.content_type));
                title = page_title(&doc);
                site = meta(&doc, &["og:site_name"]);
                if meta(&doc, &["og:type"]).is_some_and(|t| t.starts_with("video")) {
                    kind = "video";
                }
            }
            Some(Kind::Pdf) => title = Some(path_title(&d.url)),
            _ => {}
        }
    }
    Ok(json!({
        "title": title.unwrap_or_else(|| address_title(&final_url)),
        "site": site.unwrap_or_else(|| host_title(&final_url)),
        "kind": kind,
        "url": final_url.to_string(),
    }))
}

/// Opens an http(s) link in the default browser. With a browser already open, it becomes a new tab
/// there: the browser gets the user's own environment (see `host_env`), not the AppImage's.
#[tauri::command]
pub async fn open_url(app: AppHandle, url: String) -> Result<(), String> {
    let lang = i18n::current(&app);
    let url = parse_url(&url, lang)?;
    let opener = if cfg!(windows) { "explorer" } else if cfg!(target_os = "macos") { "open" } else { "xdg-open" };
    let mut cmd = std::process::Command::new(opener);
    cmd.arg(url.as_str());
    if let Ok(appdir) = std::env::var("APPDIR") {
        for (key, value) in host_env(std::env::vars(), &appdir) {
            match value {
                Some(v) => cmd.env(key, v),
                None => cmd.env_remove(key),
            };
        }
    }
    cmd.spawn()
        .map_err(|e| tr!(lang, "Could not open the browser ({e}). The link is {url}", "Não consegui abrir o navegador ({e}). O link é {url}"))?;
    Ok(())
}

/// Variables the AppImage runtime (AppRun and its GTK hook) sets only for Planst itself.
const APPIMAGE_ONLY: [&str; 12] = [
    "APPDIR", "APPIMAGE", "ARGV0", "OWD", "GTK_THEME", "GTK_DATA_PREFIX", "GTK_EXE_PREFIX",
    "GIO_LAUNCHED_DESKTOP_FILE", "GIO_LAUNCHED_DESKTOP_FILE_PID", "GDK_PIXBUF_MODULE_FILE",
    "GTK_IM_MODULE_FILE", "GIO_MODULE_DIR",
];

/// Changes that give a program started from the AppImage the user's normal environment: the
/// variables above are removed, and in the others every entry inside the AppImage
/// (`/tmp/.mount_…`) is taken out of the list (`PATH`, `LD_LIBRARY_PATH`, `XDG_DATA_DIRS`…).
/// Without this, the browser starts with the AppImage's libraries, GTK theme and data dirs, and
/// instead of handing the link to the open browser it may start a separate one.
/// `None` removes the variable.
pub fn host_env(vars: impl IntoIterator<Item = (String, String)>, appdir: &str) -> Vec<(String, Option<String>)> {
    let appdir = appdir.trim_end_matches('/');
    let mut out = Vec::new();
    if appdir.is_empty() {
        return out;
    }
    for (key, value) in vars {
        if APPIMAGE_ONLY.contains(&key.as_str()) {
            out.push((key, None));
        } else if value.contains(appdir) {
            let kept: Vec<&str> = value.split(':').filter(|p| !p.is_empty() && !p.contains(appdir)).collect();
            out.push((key, if kept.is_empty() { None } else { Some(kept.join(":")) }));
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_browser_gets_the_users_environment() {
        let m = "/tmp/.mount_PlanstX";
        let vars = [
            ("PATH", format!("{m}/usr/bin/:{m}/usr/sbin/:/home/u/.cargo/bin:/usr/bin")),
            ("LD_LIBRARY_PATH", format!("{m}/usr/lib/:{m}/usr/lib/x86_64-linux-gnu/")),
            ("XDG_DATA_DIRS", format!("{m}/usr/share/:/usr/share:/usr/share/gnome")),
            ("GSETTINGS_SCHEMA_DIR", format!("{m}//usr/share/glib-2.0/schemas")),
            ("GTK_THEME", "Adwaita:dark".to_string()),
            ("APPIMAGE", "/home/u/Planst.AppImage".to_string()),
            ("HOME", "/home/u".to_string()),
            ("LANG", "pt_BR.UTF-8".to_string()),
        ]
        .map(|(k, v)| (k.to_string(), v));
        let changes = host_env(vars, m);
        let get = |k: &str| changes.iter().find(|(key, _)| key == k).map(|(_, v)| v.clone());
        assert_eq!(get("PATH"), Some(Some("/home/u/.cargo/bin:/usr/bin".into())));
        assert_eq!(get("LD_LIBRARY_PATH"), Some(None));
        assert_eq!(get("XDG_DATA_DIRS"), Some(Some("/usr/share:/usr/share/gnome".into())));
        assert_eq!(get("GSETTINGS_SCHEMA_DIR"), Some(None));
        assert_eq!(get("GTK_THEME"), Some(None));
        assert_eq!(get("APPIMAGE"), Some(None));
        assert_eq!(get("HOME"), None, "untouched");
        assert_eq!(get("LANG"), None, "untouched");
        assert!(host_env([("PATH".to_string(), "/usr/bin".to_string())], "").is_empty());
    }

    #[test]
    fn urls_are_checked_and_completed() {
        assert_eq!(parse_url("example.com/a", Lang::En).unwrap().as_str(), "https://example.com/a");
        assert_eq!(parse_url(" https://pt.wikipedia.org/wiki/Fotossíntese ", Lang::En).unwrap().host_str(), Some("pt.wikipedia.org"));
        assert!(parse_url("file:///etc/passwd", Lang::En).is_err());
        assert!(parse_url("javascript:alert(1)", Lang::En).is_err());
        assert!(parse_url("not a url", Lang::En).is_err());
        assert!(parse_url("hello", Lang::En).is_err());
        assert_eq!(parse_url("ftp://x.org", Lang::PtBr).unwrap_err(), "Só links http e https são aceitos.");
    }

    #[test]
    fn video_hosts_are_recognized() {
        let v = |s: &str| is_video_url(&Url::parse(s).unwrap());
        assert!(v("https://www.youtube.com/watch?v=abc"));
        assert!(v("https://youtu.be/abc"));
        assert!(v("https://m.youtube.com/watch?v=abc"));
        assert!(v("https://vimeo.com/123"));
        assert!(!v("https://notyoutube.com/x"));
        assert!(!v("https://pt.wikipedia.org/wiki/V%C3%ADdeo"));
    }

    #[test]
    fn article_text_is_extracted_without_menus() {
        let html = r#"<!doctype html><html><head><title>Fallback</title>
            <meta property="og:title" content="Fotossíntese – Biologia">
            <style>.x{color:red}</style><script>var a = 1;</script></head>
            <body><header><nav><a href="/">Início</a> <a href="/sobre">Sobre</a></nav></header>
            <article><h1>Fotossíntese</h1>
            <p>A fotossíntese   ocorre nos <b>cloroplastos</b>.</p>
            <ul><li>Fase clara</li><li>Ciclo de Calvin</li></ul>
            <p>"#.to_string()
            + &"Texto longo sobre o assunto. ".repeat(20)
            + r#"</p></article><footer>© 2026 Site</footer></body></html>"#;
        let (title, text) = html_to_page(&html);
        assert_eq!(title.as_deref(), Some("Fotossíntese – Biologia"));
        assert!(text.starts_with("# Fotossíntese\n\nA fotossíntese ocorre nos cloroplastos."), "{text}");
        assert!(text.contains("- Fase clara\n- Ciclo de Calvin"), "{text}");
        for junk in ["Início", "Sobre", "color:red", "var a", "©"] {
            assert!(!text.contains(junk), "{junk} leaked into {text}");
        }
    }

    #[test]
    fn body_is_used_when_there_is_no_article() {
        let (title, text) = html_to_page("<html><head><title> Notas  de aula </title></head><body><div>Um<br>Dois</div><table><tr><td>a</td><td>b</td></tr></table></body></html>");
        assert_eq!(title.as_deref(), Some("Notas de aula"));
        assert_eq!(text, "Um\nDois\n\na | b");
    }

    #[test]
    fn charset_comes_from_the_header_or_the_meta_tag() {
        let latin1 = b"<html><head><meta charset=\"iso-8859-1\"></head><body>a\xe7\xe3o</body></html>";
        assert!(decode(latin1, "text/html").contains("ação"));
        assert!(decode(b"caf\xe9", "text/plain; charset=windows-1252").contains("café"));
        assert_eq!(decode("já".as_bytes(), "text/plain"), "já");
    }

    #[test]
    fn titles_from_the_path() {
        assert_eq!(path_title(&Url::parse("https://x.org/docs/aula%201.pdf").unwrap()), "aula 1.pdf");
        assert_eq!(path_title(&Url::parse("https://www.x.org/").unwrap()), "x.org");
        assert_eq!(address_title(&Url::parse("https://www.youtube.com/watch?v=abc").unwrap()), "youtube.com/watch?v=abc");
    }
}

#[cfg(test)]
mod local_server {
    //! download() against a tiny HTTP server on localhost: no internet needed.
    use super::*;
    use std::io::{Read, Write};

    /// Serves each response once, in order, and returns the base URL.
    fn serve(responses: Vec<(&'static str, Vec<u8>)>) -> String {
        let listener = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
        let addr = listener.local_addr().unwrap();
        std::thread::spawn(move || {
            for (content_type, body) in responses {
                let (mut s, _) = listener.accept().unwrap();
                let mut buf = [0u8; 4096];
                let _ = s.read(&mut buf);
                let head = format!("HTTP/1.1 200 OK\r\nContent-Type: {content_type}\r\nContent-Length: {}\r\nConnection: close\r\n\r\n", body.len());
                let _ = s.write_all(head.as_bytes());
                let _ = s.write_all(&body);
            }
        });
        format!("http://localhost:{}", addr.port())
    }

    #[tokio::test]
    async fn pages_are_downloaded_decoded_and_extracted() {
        let mut html = b"<html><head><title>Aula de biologia</title></head><body><nav>Menu</nav><main><h2>Fotoss\xedntese</h2><p>".to_vec();
        html.extend_from_slice(&b"A rea\xe7\xe3o ocorre nos cloroplastos. ".repeat(20));
        html.extend_from_slice(b"</p></main></body></html>");
        let base = serve(vec![("text/html; charset=iso-8859-1", html), ("text/plain", "linha 1\nlinha 2".into()), ("image/png", vec![0x89, b'P', b'N', b'G', 0, 1, 2])]);
        let url = parse_url(&format!("{base}/aula"), Lang::En).unwrap();

        let d = download(&url, SOURCE_CAP, false, Lang::En).await.unwrap();
        assert_eq!(kind_of(&d), Some(Kind::Html));
        let (title, text) = html_to_page(&decode(&d.bytes, &d.content_type));
        assert_eq!(title.as_deref(), Some("Aula de biologia"));
        assert!(text.starts_with("## Fotossíntese\n\nA reação ocorre"), "{text}");
        assert!(!text.contains("Menu"));

        let d = download(&url, SOURCE_CAP, false, Lang::En).await.unwrap();
        assert_eq!((kind_of(&d), decode(&d.bytes, &d.content_type).as_str()), (Some(Kind::Text), "linha 1\nlinha 2"));

        let d = download(&url, SOURCE_CAP, false, Lang::En).await.unwrap();
        assert_eq!(kind_of(&d), None, "an image is neither a page nor text");
    }

    #[tokio::test]
    async fn big_downloads_are_refused_or_cut() {
        let base = serve(vec![("text/html", vec![b'a'; 4000]), ("text/html", vec![b'a'; 4000])]);
        let url = parse_url(&base, Lang::PtBr).unwrap();
        let err = download(&url, 1024 * 1024 / 512, false, Lang::PtBr).await.err().unwrap();
        assert!(err.starts_with("A página é grande demais"), "{err}");
        let d = download(&url, 1000, true, Lang::PtBr).await.unwrap();
        assert_eq!(d.bytes.len(), 1000);
    }
}
