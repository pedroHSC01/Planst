//! AI providers: state, events, `ai_*` commands and dispatch by `kind`.
//!
//! Every text the user sees (errors, `detail`) exists in English and Portuguese, follows the language
//! saved in the settings and names the provider by its `label`. No API key goes into a log, error or event.

pub mod anthropic;
pub mod catalog;
pub mod claude_cli;
pub mod openai;
pub mod sse;

use futures_util::StreamExt;
use serde_json::{json, Value};
use std::collections::HashMap;
use std::path::Path;
use std::sync::Mutex;
use std::time::Duration;
use tauri::{AppHandle, Emitter, Manager, State};

use crate::i18n::{self, Lang};
use crate::settings::{self, Settings};
use crate::tr;
use catalog::Preset;
use sse::{SseMessage, SseParser, StreamEvent};

#[derive(Default)]
pub struct AppState {
    requests: Mutex<HashMap<String, tauri::async_runtime::JoinHandle<()>>>,
}

// ---------- events ----------

pub(crate) fn emit_chunk(app: &AppHandle, id: &str, text: &str) {
    let _ = app.emit("ai-chunk", json!({ "requestId": id, "text": text }));
}
pub(crate) fn emit_done(app: &AppHandle, id: &str, text: &str) {
    let _ = app.emit("ai-done", json!({ "requestId": id, "text": text }));
}
pub(crate) fn emit_error(app: &AppHandle, id: &str, message: &str) {
    let _ = app.emit("ai-error", json!({ "requestId": id, "message": message }));
}

// ---------- resolved settings of a provider ----------

/// Preset + saved settings, with defaults applied. Does not implement `Debug` on purpose (it holds the key).
pub struct Resolved {
    pub preset: &'static Preset,
    pub model: String,
    pub api_key: String,
    pub base_url: String,
    pub cli_path: String,
    pub max_tokens: u32,
    /// Language of the messages for the user.
    pub lang: Lang,
}

impl Resolved {
    /// Provider name in the user's language.
    pub fn label(&self) -> &'static str {
        self.preset.label(self.lang)
    }
}

/// Empty `model_override` → saved model of the provider → preset `defaultModel`.
/// The saved `baseUrl` only counts when the preset is `editableBaseUrl`; otherwise `defaultBaseUrl` is used.
pub fn resolve(s: &Settings, id: &str, model_override: &str) -> Resolved {
    let preset = catalog::find(id).unwrap_or(&catalog::all()[0]);
    let saved = s.of(preset.id);
    let model = [model_override.trim(), saved.model.trim(), preset.default_model]
        .into_iter()
        .find(|m| !m.is_empty())
        .unwrap_or("")
        .to_string();
    let model = if preset.kind == catalog::KIND_ANTHROPIC { settings::anthropic_model(&model) } else { model };
    let base_url = if preset.editable_base_url && !saved.base_url.trim().is_empty() {
        saved.base_url.trim()
    } else {
        preset.default_base_url
    };
    Resolved {
        preset,
        model,
        api_key: saved.api_key.trim().to_string(),
        base_url: base_url.trim_end_matches('/').to_string(),
        cli_path: saved.cli_path.trim().to_string(),
        max_tokens: s.max_tokens,
        lang: Lang::from_settings(s),
    }
}

/// Checks before calling an HTTP provider (key, model, address).
pub fn preflight_http(r: &Resolved) -> Result<(), String> {
    let (label, lang) = (r.label(), r.lang);
    if r.preset.needs_key && r.api_key.is_empty() {
        return Err(tr!(
            lang,
            "The API key for {label} is missing. Enter the key in Settings.",
            "Falta a chave de API para {label}. Informe a chave nas Configurações."
        ));
    }
    if r.base_url.is_empty() {
        return Err(tr!(
            lang,
            "Enter the server address for {label} in Settings.",
            "Informe o endereço do servidor do {label} nas Configurações."
        ));
    }
    if r.model.is_empty() {
        return Err(tr!(
            lang,
            "Choose a model for {label} in Settings.",
            "Escolha um modelo para o {label} nas Configurações."
        ));
    }
    Ok(())
}

// ---------- common helpers ----------

/// Text of a `content` (string or list of `{text}` blocks).
pub(crate) fn content_text(v: &Value) -> String {
    match v {
        Value::String(s) => s.clone(),
        Value::Array(a) => a
            .iter()
            .filter_map(|b| b.get("text").and_then(|t| t.as_str()))
            .collect::<Vec<_>>()
            .join("\n"),
        _ => String::new(),
    }
}

pub(crate) fn http_client(lang: Lang) -> Result<reqwest::Client, String> {
    reqwest::Client::builder()
        .connect_timeout(Duration::from_secs(20))
        .build()
        .map_err(|e| tr!(lang, "Could not prepare the connection: {e}", "Não consegui preparar a conexão: {e}"))
}

/// Error message from the body of an HTTP response: `error.message`, a string `error`, or a list with an object.
pub(crate) fn error_detail(body: &str) -> String {
    let Ok(v) = serde_json::from_str::<Value>(body) else { return String::new() };
    let v = match v {
        Value::Array(a) => a.into_iter().next().unwrap_or(Value::Null),
        other => other,
    };
    match &v["error"] {
        Value::String(s) => s.clone(),
        e => e["message"].as_str().unwrap_or("").to_string(),
    }
}

/// Appends the provider's error detail to a message (`" Detail: …"`), if there is any.
pub(crate) fn with_detail(lang: Lang, msg: String, detail: &str) -> String {
    if detail.is_empty() {
        msg
    } else {
        format!("{msg} {}: {detail}", lang.pick("Detail", "Detalhe"))
    }
}

/// Reads the SSE stream to the end, emitting `ai-chunk` and finally `ai-done` or `ai-error`.
/// `eof_is_done`: if the stream ends with accumulated text but without an end event, it counts as done.
pub(crate) async fn stream_sse(
    app: &AppHandle,
    id: &str,
    label: &str,
    lang: Lang,
    resp: reqwest::Response,
    map: fn(&SseMessage, Lang) -> StreamEvent,
    eof_is_done: bool,
) {
    let mut stream = resp.bytes_stream();
    let mut parser = SseParser::default();
    let mut acc = String::new();
    while let Some(chunk) = stream.next().await {
        let bytes = match chunk {
            Ok(b) => b,
            Err(e) => {
                let msg = tr!(
                    lang,
                    "The connection to {label} was interrupted: {e}",
                    "A conexão com {label} foi interrompida: {e}"
                );
                return emit_error(app, id, &msg);
            }
        };
        if apply_events(app, id, label, lang, &mut acc, parser.feed(&bytes), map) {
            return;
        }
    }
    if apply_events(app, id, label, lang, &mut acc, parser.finish(), map) {
        return;
    }
    if eof_is_done && !acc.is_empty() {
        emit_done(app, id, &acc);
    } else {
        let msg = tr!(
            lang,
            "The connection to {label} ended before the full answer. Try again.",
            "A conexão com {label} terminou antes da resposta completa. Tente de novo."
        );
        emit_error(app, id, &msg);
    }
}

/// Applies the SSE messages; returns `true` when the request is already finished (done or error).
fn apply_events(
    app: &AppHandle,
    id: &str,
    label: &str,
    lang: Lang,
    acc: &mut String,
    msgs: Vec<SseMessage>,
    map: fn(&SseMessage, Lang) -> StreamEvent,
) -> bool {
    for m in msgs {
        match map(&m, lang) {
            StreamEvent::Chunk(t) => {
                acc.push_str(&t);
                emit_chunk(app, id, &t);
            }
            StreamEvent::Done => {
                emit_done(app, id, acc);
                return true;
            }
            StreamEvent::Error(msg) => {
                emit_error(app, id, &tr!(lang, "Error reported by {label}: {msg}", "Erro reportado por {label}: {msg}"));
                return true;
            }
            StreamEvent::Ignore => {}
        }
    }
    false
}

// ---------- status ----------

fn short_version(v: &str) -> &str {
    v.split_whitespace().next().unwrap_or(v)
}

/// `ai_status` without network: builds the JSON from the resolved provider and what is known about the CLI.
pub fn status_value(r: &Resolved, cli: Option<&Path>, cli_version: Option<&str>) -> Value {
    let p = r.preset;
    let lang = r.lang;
    let is_cli = p.kind == catalog::KIND_CLAUDE_CLI;
    let key_set = !r.api_key.is_empty();
    let (ready, detail) = if is_cli {
        match cli {
            Some(path) => {
                let v = cli_version.map(|v| format!(" {}", short_version(v))).unwrap_or_default();
                let path = path.display();
                (true, tr!(lang, "Claude Code{v} at {path}", "Claude Code{v} em {path}"))
            }
            None => (false, lang.pick("Claude Code not found", "Claude Code não encontrado").to_string()),
        }
    } else if p.needs_key && !key_set {
        (false, lang.pick("The API key is missing", "Falta a chave da API").into())
    } else if r.base_url.is_empty() {
        (false, lang.pick("Enter the server address", "Informe o endereço do servidor").into())
    } else if r.model.is_empty() {
        (false, lang.pick("Choose a model", "Escolha um modelo").into())
    } else if p.kind == catalog::KIND_ANTHROPIC {
        let model = &r.model;
        (true, tr!(lang, "Key saved, model {model}", "Chave salva, modelo {model}"))
    } else {
        let url = &r.base_url;
        (true, tr!(lang, "Using {url}", "Usando {url}"))
    };
    json!({
        "provider": p.id,
        "label": r.label(),
        "kind": p.kind,
        "model": r.model,
        "ready": ready,
        "detail": detail,
        "cliFound": is_cli && cli.is_some(),
        "cliPath": if is_cli { cli.map(|c| Value::from(c.to_string_lossy().to_string())).unwrap_or(Value::Null) } else { Value::Null },
        "cliVersion": if is_cli { cli_version.map(Value::from).unwrap_or(Value::Null) } else { Value::Null },
        "apiKeySet": key_set,
        "baseUrl": if is_cli || r.base_url.is_empty() { Value::Null } else { Value::from(r.base_url.clone()) },
    })
}

// ---------- commands ----------

#[tauri::command]
pub async fn ai_providers(app: AppHandle) -> Result<Value, String> {
    let lang = i18n::current(&app);
    Ok(Value::Array(catalog::all().iter().map(|p| p.to_json(lang)).collect()))
}

#[tauri::command]
pub async fn ai_status(app: AppHandle) -> Result<Value, String> {
    let s = settings::load(&app);
    let r = resolve(&s, &s.provider, "");
    if r.preset.kind != catalog::KIND_CLAUDE_CLI {
        return Ok(status_value(&r, None, None));
    }
    let cli = claude_cli::find_cli(&r.cli_path);
    let version = match &cli {
        Some(p) => claude_cli::cli_version(p).await,
        None => None,
    };
    Ok(status_value(&r, cli.as_deref(), version.as_deref()))
}

#[tauri::command]
pub async fn ai_list_models(app: AppHandle, provider: String) -> Result<Vec<String>, String> {
    let s = settings::load(&app);
    let lang = Lang::from_settings(&s);
    let preset = catalog::find(provider.trim())
        .ok_or_else(|| tr!(lang, "Unknown provider: {provider}.", "Provedor desconhecido: {provider}."))?;
    let r = resolve(&s, preset.id, "");
    match preset.kind {
        catalog::KIND_CLAUDE_CLI => {
            let mut v: Vec<String> = preset.models.iter().map(|m| m.to_string()).collect();
            v.sort();
            Ok(v)
        }
        catalog::KIND_ANTHROPIC => anthropic::list_models(&r).await,
        _ => openai::list_models(&r).await,
    }
}

fn internal_state_error(lang: Lang) -> String {
    lang.pick("Corrupted internal state.", "Estado interno corrompido.").to_string()
}

#[tauri::command]
pub async fn ai_send(
    app: AppHandle,
    state: State<'_, AppState>,
    request_id: String,
    system: String,
    messages: Vec<Value>,
    model: Option<String>,
) -> Result<(), String> {
    let s = settings::load(&app);
    let r = resolve(&s, &s.provider, model.as_deref().unwrap_or(""));
    let lang = r.lang;
    let app2 = app.clone();
    let id = request_id.clone();
    let mut map = state.requests.lock().map_err(|_| internal_state_error(lang))?;
    // the lock is held until the insert: the task can only remove itself after it
    let handle = tauri::async_runtime::spawn(async move {
        match r.preset.kind {
            catalog::KIND_CLAUDE_CLI => claude_cli::run(&app2, &id, &system, &messages, &r).await,
            catalog::KIND_ANTHROPIC => anthropic::run(&app2, &id, &system, &messages, &r).await,
            _ => openai::run(&app2, &id, &system, &messages, &r).await,
        }
        if let Some(st) = app2.try_state::<AppState>() {
            if let Ok(mut m) = st.requests.lock() {
                m.remove(&id);
            }
        }
    });
    if let Some(old) = map.insert(request_id, handle) {
        old.abort();
    }
    Ok(())
}

#[tauri::command]
pub async fn ai_cancel(app: AppHandle, state: State<'_, AppState>, request_id: String) -> Result<(), String> {
    let lang = i18n::current(&app);
    if let Some(h) = state.requests.lock().map_err(|_| internal_state_error(lang))?.remove(&request_id) {
        // aborting the task drops the Child (kill_on_drop), the TempGuard and the HTTP stream
        h.abort();
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::settings::ProviderSettings;
    use std::path::PathBuf;

    /// Settings with a fixed language, so the tests do not depend on the environment.
    fn with(id: &str, p: ProviderSettings) -> Settings {
        let mut s = Settings { language: "en".into(), ..Settings::default() };
        s.providers.insert(id.into(), p);
        s
    }

    fn english() -> Settings {
        Settings { language: "en".into(), ..Settings::default() }
    }

    fn portuguese() -> Settings {
        Settings { language: "pt-BR".into(), ..Settings::default() }
    }

    #[test]
    fn resolve_override_saved_and_default_model() {
        let s = with("claude-cli", ProviderSettings { model: "opus".into(), ..Default::default() });
        assert_eq!(resolve(&s, "claude-cli", "").model, "opus");
        assert_eq!(resolve(&s, "claude-cli", " haiku ").model, "haiku");
        assert_eq!(resolve(&english(), "claude-cli", "").model, "sonnet");
        assert_eq!(resolve(&english(), "gemini", "").model, "");
    }

    #[test]
    fn resolve_anthropic_aliases() {
        let s = with("anthropic", ProviderSettings { model: "opus".into(), ..Default::default() });
        assert_eq!(resolve(&s, "anthropic", "").model, "claude-opus-5-5");
        assert_eq!(resolve(&s, "anthropic", "haiku").model, "claude-haiku-5-5");
        assert_eq!(resolve(&english(), "anthropic", "").model, "claude-sonnet-5-5");
        assert_eq!(resolve(&s, "anthropic", "claude-x").model, "claude-x");
    }

    #[test]
    fn resolve_base_url_only_counts_when_editable() {
        let ps = ProviderSettings { base_url: "http://my-host:1234/v1/".into(), ..Default::default() };
        assert_eq!(resolve(&with("ollama", ps.clone()), "ollama", "").base_url, "http://my-host:1234/v1");
        assert_eq!(resolve(&with("openai", ps), "openai", "").base_url, "https://api.openai.com/v1");
        assert_eq!(resolve(&english(), "ollama", "").base_url, "http://localhost:11434/v1");
        assert_eq!(resolve(&english(), "custom", "").base_url, "");
    }

    #[test]
    fn resolve_takes_the_language_from_the_settings() {
        assert_eq!(resolve(&english(), "gemini", "").lang, Lang::En);
        assert_eq!(resolve(&portuguese(), "gemini", "").lang, Lang::PtBr);
        assert_eq!(resolve(&portuguese(), "custom", "").label(), "Outro compatível com OpenAI");
        assert_eq!(resolve(&english(), "custom", "").label(), "Other OpenAI-compatible");
    }

    #[test]
    fn preflight_http_messages() {
        let s = english();
        let e = preflight_http(&resolve(&s, "gemini", "m")).unwrap_err();
        assert!(e.contains("Google Gemini") && e.contains("API key"), "{e}");

        let s = with("gemini", ProviderSettings { api_key: "AIza".into(), ..Default::default() });
        assert_eq!(preflight_http(&resolve(&s, "gemini", "")).unwrap_err(), "Choose a model for Google Gemini in Settings.");
        assert!(preflight_http(&resolve(&s, "gemini", "gemini-x")).is_ok());

        // local without a key: ok
        assert!(preflight_http(&resolve(&english(), "ollama", "llama3.2")).is_ok());
        // custom without an address
        let e = preflight_http(&resolve(&english(), "custom", "m")).unwrap_err();
        assert!(e.contains("server address"), "{e}");
    }

    #[test]
    fn preflight_http_message_is_bilingual() {
        let mut s = with("gemini", ProviderSettings { api_key: "AIza".into(), ..Default::default() });
        assert_eq!(preflight_http(&resolve(&s, "gemini", "")).unwrap_err(), "Choose a model for Google Gemini in Settings.");
        s.language = "pt-BR".into();
        assert_eq!(
            preflight_http(&resolve(&s, "gemini", "")).unwrap_err(),
            "Escolha um modelo para o Google Gemini nas Configurações."
        );
        let e = preflight_http(&resolve(&portuguese(), "custom", "m")).unwrap_err();
        assert!(e.contains("endereço"), "{e}");
    }

    #[test]
    fn status_cli() {
        let r = resolve(&english(), "claude-cli", "");
        let p = PathBuf::from("/home/x/.local/bin/claude");
        let v = status_value(&r, Some(&p), Some("2.1.5 (Claude Code)"));
        assert_eq!(v["ready"], true);
        assert_eq!(v["detail"], "Claude Code 2.1.5 at /home/x/.local/bin/claude");
        assert_eq!(v["cliFound"], true);
        assert_eq!(v["cliPath"], "/home/x/.local/bin/claude");
        assert_eq!(v["cliVersion"], "2.1.5 (Claude Code)");
        assert_eq!(v["baseUrl"], Value::Null);
        assert_eq!(v["apiKeySet"], false);
        assert_eq!(v["model"], "sonnet");

        let v = status_value(&r, None, None);
        assert_eq!(v["ready"], false);
        assert_eq!(v["detail"], "Claude Code not found");
        assert_eq!(v["cliFound"], false);
        assert_eq!(v["cliPath"], Value::Null);
    }

    #[test]
    fn status_cli_in_portuguese() {
        let r = resolve(&portuguese(), "claude-cli", "");
        let p = PathBuf::from("/home/x/.local/bin/claude");
        let v = status_value(&r, Some(&p), Some("2.1.5 (Claude Code)"));
        assert_eq!(v["detail"], "Claude Code 2.1.5 em /home/x/.local/bin/claude");
        assert_eq!(status_value(&r, None, None)["detail"], "Claude Code não encontrado");
    }

    #[test]
    fn status_http() {
        let v = status_value(&resolve(&english(), "gemini", ""), None, None);
        assert_eq!((v["ready"].as_bool(), v["detail"].as_str()), (Some(false), Some("The API key is missing")));
        assert_eq!(v["cliFound"], false);
        assert_eq!(v["kind"], "openai");

        let s = with("gemini", ProviderSettings { api_key: "k".into(), ..Default::default() });
        let v = status_value(&resolve(&s, "gemini", ""), None, None);
        assert_eq!((v["ready"].as_bool(), v["detail"].as_str()), (Some(false), Some("Choose a model")));
        assert_eq!(v["apiKeySet"], true);

        let s = with("gemini", ProviderSettings { api_key: "k".into(), model: "g".into(), ..Default::default() });
        assert_eq!(status_value(&resolve(&s, "gemini", ""), None, None)["ready"], true);

        // ollama: no key, but it needs a model
        let v = status_value(&resolve(&english(), "ollama", ""), None, None);
        assert_eq!(v["detail"], "Choose a model");
        let s = with("ollama", ProviderSettings { model: "llama3.2".into(), ..Default::default() });
        let v = status_value(&resolve(&s, "ollama", ""), None, None);
        assert_eq!((v["ready"].as_bool(), v["detail"].as_str()), (Some(true), Some("Using http://localhost:11434/v1")));
        assert_eq!(v["baseUrl"], "http://localhost:11434/v1");

        // custom without an address
        let v = status_value(&resolve(&english(), "custom", "m"), None, None);
        assert_eq!(v["ready"], false);
        assert_eq!(v["detail"], "Enter the server address");

        // anthropic has a default model: the key is enough
        let s = with("anthropic", ProviderSettings { api_key: "k".into(), ..Default::default() });
        let v = status_value(&resolve(&s, "anthropic", ""), None, None);
        assert_eq!((v["ready"].as_bool(), v["detail"].as_str()), (Some(true), Some("Key saved, model claude-sonnet-5-5")));
    }

    #[test]
    fn status_http_in_portuguese() {
        let v = status_value(&resolve(&portuguese(), "gemini", ""), None, None);
        assert_eq!(v["detail"], "Falta a chave da API");
        assert_eq!(v["label"], "Google Gemini");
        let v = status_value(&resolve(&portuguese(), "anthropic", ""), None, None);
        assert_eq!(v["label"], "API da Anthropic");
        let v = status_value(&resolve(&english(), "anthropic", ""), None, None);
        assert_eq!(v["label"], "Anthropic API");
    }

    #[test]
    fn status_does_not_leak_the_key() {
        let s = with("openai", ProviderSettings { api_key: "sk-secret-123456789".into(), model: "m".into(), ..Default::default() });
        assert!(!status_value(&resolve(&s, "openai", ""), None, None).to_string().contains("secret"));
    }

    #[test]
    fn http_error_detail() {
        assert_eq!(error_detail(r#"{"error":{"message":"quota"}}"#), "quota");
        assert_eq!(error_detail(r#"[{"error":{"message":"in a list"}}]"#), "in a list");
        assert_eq!(error_detail(r#"{"error":"text"}"#), "text");
        assert_eq!(error_detail("<html>"), "");
        assert_eq!(error_detail("[]"), "");
    }

    #[test]
    fn detail_is_appended_in_the_chosen_language() {
        assert_eq!(with_detail(Lang::En, "Oops.".into(), "quota"), "Oops. Detail: quota");
        assert_eq!(with_detail(Lang::PtBr, "Ops.".into(), "cota"), "Ops. Detalhe: cota");
        assert_eq!(with_detail(Lang::En, "Oops.".into(), ""), "Oops.");
    }

    #[test]
    fn content_text_from_blocks() {
        assert_eq!(content_text(&json!("hi")), "hi");
        assert_eq!(content_text(&json!([{"type":"text","text":"a"},{"type":"image"},{"text":"b"}])), "a\nb");
        assert_eq!(content_text(&Value::Null), "");
    }

    #[test]
    fn internal_state_error_is_bilingual() {
        assert_eq!(internal_state_error(Lang::En), "Corrupted internal state.");
        assert_eq!(internal_state_error(Lang::PtBr), "Estado interno corrompido.");
    }
}
