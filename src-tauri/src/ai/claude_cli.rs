//! `kind: claude-cli`: `claude -p` process (stream-json), which uses the Pro/Max subscription.
//! Never use `--bare`: it ignores the OAuth login and the subscription stops working.

use serde_json::Value;
use std::path::{Path, PathBuf};
use std::process::Stdio;
use std::sync::{Arc, Mutex};
use std::time::Duration;
use tauri::AppHandle;
use tokio::io::{AsyncBufReadExt, AsyncWriteExt, BufReader};
use tokio::process::Command;

use super::{content_text, emit_chunk, emit_done, emit_error, emit_tool, Resolved, ToolCall};
use crate::i18n::Lang;
use crate::tr;

pub fn msg_cli_not_found(lang: Lang) -> &'static str {
    lang.pick(
        "Could not find Claude Code. Install it with `npm install -g @anthropic-ai/claude-code`, run `claude` once to log in, or enter the path in Settings.",
        "Não encontrei o Claude Code. Instale com `npm install -g @anthropic-ai/claude-code`, rode `claude` uma vez para fazer login, ou informe o caminho nas Configurações.",
    )
}

pub fn msg_not_logged(lang: Lang) -> &'static str {
    lang.pick(
        "Claude Code is not logged in. Open a terminal, run `claude` and log in with your Pro account.",
        "O Claude Code não está logado. Abra um terminal, rode `claude` e faça login com sua conta Pro.",
    )
}

/// Names the Claude Code binary can have: `claude` on Linux/macOS; on Windows the native
/// installer ships `claude.exe` and npm creates `claude.cmd`.
fn cli_names() -> &'static [&'static str] {
    if cfg!(windows) {
        &["claude.exe", "claude.cmd"]
    } else {
        &["claude"]
    }
}

pub fn find_cli(cli_path: &str) -> Option<PathBuf> {
    let custom = cli_path.trim();
    if !custom.is_empty() {
        let p = PathBuf::from(custom);
        return if p.is_file() { Some(p) } else { None };
    }
    if let Some(path) = std::env::var_os("PATH") {
        for dir in std::env::split_paths(&path) {
            for name in cli_names() {
                let c = dir.join(name);
                if c.is_file() {
                    return Some(c);
                }
            }
        }
    }
    let mut extras: Vec<PathBuf> = Vec::new();
    let home = std::env::var_os("HOME").or_else(|| std::env::var_os("USERPROFILE")).map(PathBuf::from);
    if cfg!(windows) {
        if let Some(home) = &home {
            extras.push(home.join(".local").join("bin").join("claude.exe"));
        }
        if let Some(appdata) = std::env::var_os("APPDATA") {
            extras.push(PathBuf::from(appdata).join("npm").join("claude.cmd"));
        }
    } else {
        if let Some(home) = &home {
            extras.push(home.join(".local/bin/claude"));
            extras.push(home.join(".npm-global/bin/claude"));
            extras.push(home.join(".claude/local/claude"));
        }
        extras.push(PathBuf::from("/usr/local/bin/claude"));
    }
    extras.into_iter().find(|p| p.is_file())
}

/// On Windows, a GUI app that starts a console program opens a console window for it; this
/// flag (CREATE_NO_WINDOW) keeps it hidden. No-op elsewhere.
pub fn hide_console(cmd: &mut Command) -> &mut Command {
    #[cfg(windows)]
    cmd.creation_flags(0x0800_0000);
    cmd
}

/// Builds the text sent to the CLI through stdin. This is prompt text for the model, not a message
/// for the user, so it is English only (the system prompt tells the model which language to answer in).
pub fn build_stdin(messages: &[Value]) -> String {
    let get = |m: &Value| (
        m.get("role").and_then(|r| r.as_str()).unwrap_or("user").to_string(),
        content_text(m.get("content").unwrap_or(&Value::Null)),
    );
    if messages.len() <= 1 {
        return messages.first().map(|m| get(m).1).unwrap_or_default();
    }
    let (last, hist) = messages.split_last().unwrap();
    let mut out = String::from("<history>\n");
    for m in hist {
        let (role, text) = get(m);
        let who = if role == "assistant" { "Assistant" } else { "Student" };
        out.push_str(&format!("[{who}]: {text}\n"));
    }
    out.push_str("</history>\n\nNow answer the student's last message, continuing the conversation above:\n");
    out.push_str(&get(last).1);
    out
}

// ---------- CLI JSONL parser ----------

#[derive(Debug, PartialEq)]
pub enum CliEvent {
    Chunk(String),
    /// A new assistant turn starts (after a tool ran): its text is separated from the last one.
    TurnStart,
    /// The model called its web search; holds the query.
    Searching(String),
    Error(String),
    Result { is_error: bool, text: String },
    Ignore,
}

fn map_cli_error(code: &str, text: &str, lang: Lang) -> String {
    let low = format!("{code} {text}").to_lowercase();
    if code == "authentication_failed"
        || low.contains("not logged in")
        || low.contains("/login")
        || low.contains("invalid api key")
        || low.contains("authentication")
    {
        return msg_not_logged(lang).into();
    }
    if code == "rate_limit" || low.contains("rate limit") || low.contains("usage limit") || low.contains("limit reached") {
        let msg = tr!(
            lang,
            "You reached your Claude usage limit. Wait for the window to renew and try again.",
            "Você atingiu o limite de uso do Claude. Aguarde a janela renovar e tente de novo."
        );
        return super::with_detail(lang, msg, text);
    }
    if text.is_empty() {
        tr!(lang, "Claude Code returned an error ({code}).", "O Claude Code retornou um erro ({code}).")
    } else {
        tr!(lang, "Claude Code returned an error ({code}): {text}", "O Claude Code retornou um erro ({code}): {text}")
    }
}

pub fn parse_cli_line(line: &str, lang: Lang) -> CliEvent {
    let line = line.trim();
    if line.is_empty() {
        return CliEvent::Ignore;
    }
    let Ok(v) = serde_json::from_str::<Value>(line) else { return CliEvent::Ignore };
    match v.get("type").and_then(|t| t.as_str()) {
        Some("stream_event") => {
            let ev = &v["event"];
            if ev["type"] == "message_start" {
                return CliEvent::TurnStart;
            }
            if ev["type"] == "content_block_delta" && ev["delta"]["type"] == "text_delta" {
                if let Some(t) = ev["delta"]["text"].as_str() {
                    return CliEvent::Chunk(t.to_string());
                }
            }
            CliEvent::Ignore
        }
        Some("assistant") => {
            let err = match v.get("error") {
                Some(Value::String(s)) if !s.is_empty() => Some(s.clone()),
                Some(Value::Null) | None => None,
                Some(other) => Some(other.to_string()),
            };
            let api_err = v.get("is_api_error_message").and_then(|b| b.as_bool()).unwrap_or(false);
            if let Some(code) = err.or(if api_err { Some("api_error".to_string()) } else { None }) {
                let text = content_text(&v["message"]["content"]);
                return CliEvent::Error(map_cli_error(&code, &text, lang));
            }
            let search = v["message"]["content"].as_array().and_then(|blocks| {
                blocks.iter().find(|b| b["type"] == "tool_use" && b["name"] == "WebSearch").map(|b| b["input"]["query"].as_str().unwrap_or("").to_string())
            });
            search.map(CliEvent::Searching).unwrap_or(CliEvent::Ignore)
        }
        Some("result") => CliEvent::Result {
            is_error: v.get("is_error").and_then(|b| b.as_bool()).unwrap_or(false),
            text: v.get("result").and_then(|r| r.as_str()).unwrap_or("").to_string(),
        },
        _ => CliEvent::Ignore,
    }
}

// ---------- execution ----------

struct TempGuard(PathBuf);
impl Drop for TempGuard {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

/// Puts the binary's directory in front of PATH (GUI apps do not inherit the shell PATH,
/// and the CLI script usually depends on the `node` that sits next to it).
fn path_with_cli_dir(cli: &Path) -> Option<std::ffi::OsString> {
    let dir = cli.parent()?;
    let mut paths = vec![dir.to_path_buf()];
    if let Some(p) = std::env::var_os("PATH") {
        paths.extend(std::env::split_paths(&p));
    }
    std::env::join_paths(paths).ok()
}

pub async fn run(app: &AppHandle, id: &str, system: &str, messages: &[Value], r: &Resolved) {
    let (label, lang) = (r.label(), r.lang);
    let Some(cli) = find_cli(&r.cli_path) else {
        return emit_error(app, id, msg_cli_not_found(lang));
    };
    // temporary folder: <tmp>/cwd (empty) + <tmp>/system.txt
    let root = std::env::temp_dir().join(format!(
        "planst-{}-{:x}",
        id.chars().filter(|c| c.is_ascii_alphanumeric()).take(24).collect::<String>(),
        crate::storage::rand_u64()
    ));
    let cwd = root.join("cwd");
    if let Err(e) = std::fs::create_dir_all(&cwd) {
        let msg = tr!(lang, "Could not create the temporary folder: {e}", "Não consegui criar a pasta temporária: {e}");
        return emit_error(app, id, &msg);
    }
    let _guard = TempGuard(root.clone());
    let sys_file = root.join("system.txt");
    if let Err(e) = std::fs::write(&sys_file, system) {
        let msg = tr!(lang, "Could not write the system prompt: {e}", "Não consegui gravar o prompt de sistema: {e}");
        return emit_error(app, id, &msg);
    }

    let mut cmd = Command::new(&cli);
    hide_console(&mut cmd);
    cmd.args(["-p", "--output-format", "stream-json", "--verbose", "--include-partial-messages", "--system-prompt-file"])
        .arg(&sys_file)
        // only the web search, when it is on: the CLI's own WebSearch (it counts against the plan)
        .args(if r.web_search { ["--tools", "WebSearch", "--allowedTools", "WebSearch"].as_slice() } else { ["--tools", ""].as_slice() })
        .args(["--no-session-persistence", "--strict-mcp-config", "--model"])
        .arg(&r.model)
        .current_dir(&cwd)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .env_remove("ANTHROPIC_API_KEY")
        .kill_on_drop(true);
    if let Some(joined) = path_with_cli_dir(&cli) {
        cmd.env("PATH", joined);
    }
    let mut child = match cmd.spawn() {
        Ok(c) => c,
        Err(e) => {
            let path = cli.display();
            let msg = tr!(lang, "Could not start {label} ({path}): {e}", "Não consegui iniciar o {label} ({path}): {e}");
            return emit_error(app, id, &msg);
        }
    };

    let stdin_text = build_stdin(messages);
    if let Some(mut stdin) = child.stdin.take() {
        tokio::spawn(async move {
            let _ = stdin.write_all(stdin_text.as_bytes()).await;
            let _ = stdin.shutdown().await;
        });
    }
    let stderr_lines: Arc<Mutex<Vec<String>>> = Arc::new(Mutex::new(Vec::new()));
    if let Some(stderr) = child.stderr.take() {
        let buf = stderr_lines.clone();
        tokio::spawn(async move {
            let mut lines = BufReader::new(stderr).lines();
            while let Ok(Some(l)) = lines.next_line().await {
                let mut b = buf.lock().unwrap();
                b.push(l);
                if b.len() > 20 {
                    b.remove(0);
                }
            }
        });
    }
    let Some(stdout) = child.stdout.take() else {
        let msg = lang.pick("Could not read the Claude Code output.", "Não consegui ler a saída do Claude Code.");
        return emit_error(app, id, msg);
    };
    let mut lines = BufReader::new(stdout).lines();
    let mut acc = String::new();
    loop {
        match lines.next_line().await {
            Ok(Some(line)) => match parse_cli_line(&line, lang) {
                CliEvent::Chunk(t) => {
                    acc.push_str(&t);
                    emit_chunk(app, id, &t);
                }
                CliEvent::TurnStart => {
                    if !acc.is_empty() && !acc.ends_with("\n\n") {
                        acc.push_str("\n\n");
                        emit_chunk(app, id, "\n\n");
                    }
                }
                CliEvent::Searching(query) => {
                    let call = ToolCall { id: String::new(), name: crate::search::TOOL_NAME.into(), input: serde_json::json!({ "query": query }) };
                    emit_tool(app, id, &call);
                }
                CliEvent::Error(m) => return emit_error(app, id, &m),
                CliEvent::Result { is_error, text } => {
                    if is_error {
                        let m = if text.is_empty() {
                            lang.pick("Claude Code finished with an error.", "O Claude Code terminou com erro.").to_string()
                        } else {
                            map_cli_error("", &text, lang)
                        };
                        return emit_error(app, id, &m);
                    }
                    // `result` holds only the last turn; the streamed text has the whole answer
                    let final_text = if acc.trim().is_empty() { text } else { acc };
                    return emit_done(app, id, &final_text);
                }
                CliEvent::Ignore => {}
            },
            Ok(None) => break,
            Err(e) => {
                let msg = tr!(lang, "Error reading the Claude Code output: {e}", "Erro ao ler a saída do Claude Code: {e}");
                return emit_error(app, id, &msg);
            }
        }
    }
    let _ = child.wait().await;
    tokio::time::sleep(Duration::from_millis(50)).await;
    let tail = stderr_lines.lock().unwrap().join("\n");
    let tail = tail.trim();
    let msg = if tail.is_empty() {
        lang.pick("Claude Code finished without sending an answer.", "O Claude Code terminou sem enviar resposta.").to_string()
    } else {
        tr!(
            lang,
            "Claude Code finished without sending an answer. Details:\n{tail}",
            "O Claude Code terminou sem enviar resposta. Detalhes:\n{tail}"
        )
    };
    emit_error(app, id, &msg);
}

pub async fn cli_version(cli: &Path) -> Option<String> {
    let mut cmd = Command::new(cli);
    hide_console(&mut cmd);
    cmd.arg("--version").stdin(Stdio::null()).kill_on_drop(true);
    if let Some(j) = path_with_cli_dir(cli) {
        cmd.env("PATH", j);
    }
    let out = tokio::time::timeout(Duration::from_secs(8), cmd.output()).await.ok()?.ok()?;
    if !out.status.success() {
        return None;
    }
    let v = String::from_utf8_lossy(&out.stdout).trim().to_string();
    if v.is_empty() { None } else { Some(v) }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    const EN: Lang = Lang::En;

    #[test]
    fn cli_chunk() {
        let l = r#"{"type":"stream_event","event":{"type":"content_block_delta","index":0,"delta":{"type":"text_delta","text":"Hello"}}}"#;
        assert_eq!(parse_cli_line(l, EN), CliEvent::Chunk("Hello".into()));
    }

    #[test]
    fn cli_ignores() {
        assert_eq!(parse_cli_line("this is not json", EN), CliEvent::Ignore);
        assert_eq!(parse_cli_line(r#"{"type":"system","subtype":"init"}"#, EN), CliEvent::Ignore);
        assert_eq!(
            parse_cli_line(r#"{"type":"assistant","message":{"content":[{"type":"text","text":"hi"}]}}"#, EN),
            CliEvent::Ignore
        );
    }

    #[test]
    fn cli_login_error() {
        let l = r#"{"type":"assistant","error":"authentication_failed","is_api_error_message":true,"message":{"content":[{"type":"text","text":"Not logged in · Please run /login"}]}}"#;
        assert_eq!(parse_cli_line(l, EN), CliEvent::Error(msg_not_logged(EN).into()));
        assert_eq!(parse_cli_line(l, Lang::PtBr), CliEvent::Error(msg_not_logged(Lang::PtBr).into()));
        assert_ne!(msg_not_logged(EN), msg_not_logged(Lang::PtBr));
    }

    #[test]
    fn cli_errors_in_both_languages() {
        assert_eq!(
            map_cli_error("rate_limit", "resets at 5pm", EN),
            "You reached your Claude usage limit. Wait for the window to renew and try again. Detail: resets at 5pm"
        );
        assert_eq!(
            map_cli_error("rate_limit", "", Lang::PtBr),
            "Você atingiu o limite de uso do Claude. Aguarde a janela renovar e tente de novo."
        );
        assert_eq!(map_cli_error("boom", "", EN), "Claude Code returned an error (boom).");
        assert_eq!(map_cli_error("boom", "x", Lang::PtBr), "O Claude Code retornou um erro (boom): x");
    }

    #[test]
    fn cli_turns_and_web_search() {
        assert_eq!(parse_cli_line(r#"{"type":"stream_event","event":{"type":"message_start","message":{}}}"#, EN), CliEvent::TurnStart);
        let l = r#"{"type":"assistant","message":{"content":[{"type":"tool_use","name":"WebSearch","input":{"query":"roblox luau docs","mode":"standard"}}]}}"#;
        assert_eq!(parse_cli_line(l, EN), CliEvent::Searching("roblox luau docs".into()));
        let other = r#"{"type":"assistant","message":{"content":[{"type":"tool_use","name":"Read","input":{}}]}}"#;
        assert_eq!(parse_cli_line(other, EN), CliEvent::Ignore);
    }

    #[test]
    fn cli_result() {
        let ok = r#"{"type":"result","subtype":"success","is_error":false,"result":"final text"}"#;
        assert_eq!(parse_cli_line(ok, EN), CliEvent::Result { is_error: false, text: "final text".into() });
        let bad = r#"{"type":"result","is_error":true,"result":"failed"}"#;
        assert_eq!(parse_cli_line(bad, EN), CliEvent::Result { is_error: true, text: "failed".into() });
    }

    #[test]
    fn stdin_with_one_message() {
        let m = vec![json!({"role":"user","content":"Question?"})];
        assert_eq!(build_stdin(&m), "Question?");
    }

    #[test]
    fn stdin_with_history() {
        let m = vec![
            json!({"role":"user","content":"A"}),
            json!({"role":"assistant","content":"B"}),
            json!({"role":"user","content":"C"}),
        ];
        assert_eq!(
            build_stdin(&m),
            "<history>\n[Student]: A\n[Assistant]: B\n</history>\n\nNow answer the student's last message, continuing the conversation above:\nC"
        );
    }

    #[test]
    fn cli_missing_at_a_nonexistent_path() {
        assert!(find_cli("/path/that/does/not/exist/claude").is_none());
    }

    #[test]
    fn cli_dir_goes_first_in_path() {
        let p = path_with_cli_dir(Path::new("/opt/x/bin/claude")).unwrap();
        let first = std::env::split_paths(&p).next().unwrap();
        assert_eq!(first, PathBuf::from("/opt/x/bin"));
    }
}
