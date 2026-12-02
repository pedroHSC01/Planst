//! `kind: openai`: `POST {baseUrl}/chat/completions` with SSE in the OpenAI format.
//! Serves OpenAI, Gemini, OpenRouter, DeepSeek, Groq, Mistral, Ollama, LM Studio and compatible servers.

use serde_json::{json, Value};
use std::time::Duration;
use tauri::AppHandle;

use super::sse::{SseMessage, StreamEvent};
use super::{content_text, emit_error, error_detail, http_client, preflight_http, stream_sse, with_detail, Resolved};
use crate::i18n::Lang;
use crate::tr;

/// Request body: system as the first message and the token limit as
/// `max_completion_tokens` for the `openai` preset (new models refuse `max_tokens`) or `max_tokens` for the others.
pub fn build_openai_body(preset_id: &str, model: &str, max_tokens: u32, system: &str, messages: &[Value]) -> Value {
    let mut all = vec![json!({ "role": "system", "content": system })];
    for m in messages {
        let role = m.get("role").and_then(|r| r.as_str()).unwrap_or("user");
        all.push(json!({ "role": role, "content": content_text(m.get("content").unwrap_or(&Value::Null)) }));
    }
    let mut body = json!({ "model": model, "stream": true, "messages": all });
    let limit = if preset_id == "openai" { "max_completion_tokens" } else { "max_tokens" };
    body[limit] = json!(max_tokens);
    body
}

/// Interprets the `data` of an SSE message in the OpenAI format.
pub fn map_event(m: &SseMessage, lang: Lang) -> StreamEvent {
    let data = m.data.trim();
    if data == "[DONE]" {
        return StreamEvent::Done;
    }
    let Ok(v) = serde_json::from_str::<Value>(data) else { return StreamEvent::Ignore };
    if let Some(err) = v.get("error").filter(|e| !e.is_null()) {
        let msg = match err {
            Value::String(s) => s.as_str(),
            e => e["message"].as_str().unwrap_or(""),
        };
        let msg = if msg.is_empty() { lang.pick("unknown error", "erro desconhecido") } else { msg };
        return StreamEvent::Error(msg.to_string());
    }
    match v["choices"][0]["delta"]["content"].as_str() {
        Some(t) if !t.is_empty() => StreamEvent::Chunk(t.to_string()),
        _ => StreamEvent::Ignore, // delta with only `role`, `finish_reason`, `reasoning_content`...
    }
}

pub fn http_error(label: &str, status: u16, body: &str, lang: Lang) -> String {
    let detail = error_detail(body);
    let with = |msg: String| with_detail(lang, msg, &detail);
    match status {
        401 | 403 => tr!(
            lang,
            "Invalid API key or no permission at {label}. Check the key in Settings.",
            "Chave de API inválida ou sem permissão em {label}. Confira a chave nas Configurações."
        ),
        404 => with(tr!(
            lang,
            "Model or address not found at {label}. Check the model and the address in Settings.",
            "Modelo ou endereço não encontrado em {label}. Confira o modelo e o endereço nas Configurações."
        )),
        429 => with(tr!(
            lang,
            "Usage limit or quota reached at {label}. Wait a moment or check your plan, then try again.",
            "Limite de uso ou cota de {label} atingido. Aguarde um pouco ou confira seu plano e tente de novo."
        )),
        _ if !detail.is_empty() => tr!(lang, "Error at {label} (HTTP {status}): {detail}", "Erro em {label} (HTTP {status}): {detail}"),
        _ => tr!(lang, "Error at {label} (HTTP {status}).", "Erro em {label} (HTTP {status})."),
    }
}

fn connect_error(r: &Resolved, e: &reqwest::Error) -> String {
    let (label, lang, url) = (r.label(), r.lang, &r.base_url);
    if r.preset.local {
        tr!(lang, "Could not reach {label} at {url}. Is it running?", "Não consegui falar com o {label} em {url}. Ele está aberto?")
    } else {
        tr!(
            lang,
            "Could not connect to {label}. Check your internet connection. ({e})",
            "Não consegui conectar a {label}. Verifique sua internet. ({e})"
        )
    }
}

fn authorized(req: reqwest::RequestBuilder, r: &Resolved) -> reqwest::RequestBuilder {
    let req = if r.api_key.is_empty() { req } else { req.bearer_auth(&r.api_key) };
    if r.preset.id == "openrouter" { req.header("X-Title", "Planst") } else { req }
}

pub async fn run(app: &AppHandle, id: &str, system: &str, messages: &[Value], r: &Resolved) {
    let (label, lang) = (r.label(), r.lang);
    if let Err(m) = preflight_http(r) {
        return emit_error(app, id, &m);
    }
    let client = match http_client(lang) {
        Ok(c) => c,
        Err(m) => return emit_error(app, id, &m),
    };
    let body = build_openai_body(r.preset.id, &r.model, r.max_tokens, system, messages);
    let req = client
        .post(format!("{}/chat/completions", r.base_url))
        .header("content-type", "application/json")
        .json(&body);
    let resp = match authorized(req, r).send().await {
        Ok(resp) => resp,
        Err(e) => return emit_error(app, id, &connect_error(r, &e)),
    };
    let status = resp.status().as_u16();
    if status != 200 {
        let text = resp.text().await.unwrap_or_default();
        return emit_error(app, id, &http_error(label, status, &text, lang));
    }
    stream_sse(app, id, label, lang, resp, map_event, true).await;
}

/// Model ids: `data[].id` (or `models[].name`), without Gemini's `models/` prefix, sorted.
pub fn parse_models(body: &Value) -> Vec<String> {
    let pick = |list: &Value, key: &str| -> Vec<String> {
        list.as_array()
            .map(|a| a.iter().filter_map(|m| m[key].as_str()).map(String::from).collect())
            .unwrap_or_default()
    };
    let mut v = pick(&body["data"], "id");
    if v.is_empty() {
        v = pick(&body["models"], "name");
    }
    let mut v: Vec<String> = v.into_iter().map(|m| m.strip_prefix("models/").map(String::from).unwrap_or(m)).collect();
    v.sort();
    v.dedup();
    v
}

pub async fn list_models(r: &Resolved) -> Result<Vec<String>, String> {
    let (label, lang) = (r.label(), r.lang);
    if r.preset.needs_key && r.api_key.is_empty() {
        return Err(tr!(
            lang,
            "The API key for {label} is missing. Enter the key in Settings and save.",
            "Falta a chave de API para {label}. Informe a chave nas Configurações e salve."
        ));
    }
    if r.base_url.is_empty() {
        return Err(tr!(
            lang,
            "Enter the server address for {label} in Settings and save.",
            "Informe o endereço do servidor do {label} nas Configurações e salve."
        ));
    }
    let req = http_client(lang)?.get(format!("{}/models", r.base_url)).timeout(Duration::from_secs(20));
    let resp = authorized(req, r).send().await.map_err(|e| connect_error(r, &e))?;
    let status = resp.status().as_u16();
    let text = resp.text().await.map_err(|e| {
        tr!(lang, "The connection to {label} was interrupted: {e}", "A conexão com {label} foi interrompida: {e}")
    })?;
    if status != 200 {
        return Err(http_error(label, status, &text, lang));
    }
    let v: Value = serde_json::from_str(&text).map_err(|_| {
        tr!(
            lang,
            "{label} returned a list of models that could not be understood.",
            "{label} devolveu uma lista de modelos que não entendi."
        )
    })?;
    Ok(parse_models(&v))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ai::sse::SseParser;

    /// Feeds the pieces to the SSE parser and returns the interpreted events.
    fn events(chunks: &[&str]) -> Vec<StreamEvent> {
        let mut p = SseParser::default();
        chunks.iter().flat_map(|c| p.feed(c.as_bytes())).map(|m| map_event(&m, Lang::En)).collect()
    }

    #[test]
    fn sse_chunks_and_done() {
        let evs = events(&[
            "data: {\"choices\":[{\"delta\":{\"content\":\"Hello\"}}]}\n\n",
            "data: {\"choices\":[{\"delta\":{\"content\":\", world\"},\"finish_reason\":null}]}\n\n",
            "data: [DONE]\n\n",
        ]);
        assert_eq!(evs, vec![StreamEvent::Chunk("Hello".into()), StreamEvent::Chunk(", world".into()), StreamEvent::Done]);
    }

    #[test]
    fn sse_error_message() {
        let evs = events(&["data: {\"error\":{\"message\":\"quota exhausted\",\"code\":429}}\n\n"]);
        assert_eq!(evs, vec![StreamEvent::Error("quota exhausted".into())]);
        let evs = events(&["data: {\"error\":\"loose text\"}\n\n"]);
        assert_eq!(evs, vec![StreamEvent::Error("loose text".into())]);
    }

    #[test]
    fn sse_error_without_message_uses_the_language() {
        let m = SseMessage { event: "".into(), data: r#"{"error":{}}"#.into() };
        assert_eq!(map_event(&m, Lang::En), StreamEvent::Error("unknown error".into()));
        assert_eq!(map_event(&m, Lang::PtBr), StreamEvent::Error("erro desconhecido".into()));
    }

    #[test]
    fn sse_delta_with_only_role_is_ignored() {
        let evs = events(&[
            "data: {\"choices\":[{\"delta\":{\"role\":\"assistant\"}}]}\n\n",
            "data: {\"choices\":[{\"delta\":{\"role\":\"assistant\",\"content\":\"\"}}]}\n\n",
            "data: {\"choices\":[{\"delta\":{},\"finish_reason\":\"stop\"}]}\n\n",
            "data: {\"choices\":[]}\n\n",
            "data: not json\n\n",
        ]);
        assert!(evs.iter().all(|e| *e == StreamEvent::Ignore), "{evs:?}");
        assert_eq!(evs.len(), 5);
    }

    #[test]
    fn sse_pieces_cut_in_the_middle_of_a_line() {
        let evs = events(&[
            "data: {\"choices\":[{\"delta\":{\"con",
            "tent\":\"Pi\"}}]}\n",
            "\ndata: {\"choices\":[{\"delta\":{\"content\":\"ece\"}}]}\n\ndata: [DO",
            "NE]\n\n",
        ]);
        assert_eq!(evs, vec![StreamEvent::Chunk("Pi".into()), StreamEvent::Chunk("ece".into()), StreamEvent::Done]);
    }

    #[test]
    fn openai_body_uses_max_completion_tokens() {
        let msgs = vec![json!({"role":"user","content":"hi"}), json!({"role":"assistant","content":[{"type":"text","text":"hello"}]})];
        let b = build_openai_body("openai", "gpt-x", 1234, "SYS", &msgs);
        assert_eq!(b["max_completion_tokens"], 1234);
        assert!(b.get("max_tokens").is_none());
        assert_eq!(b["model"], "gpt-x");
        assert_eq!(b["stream"], true);
        assert_eq!(b["messages"][0], json!({"role":"system","content":"SYS"}));
        assert_eq!(b["messages"][1], json!({"role":"user","content":"hi"}));
        assert_eq!(b["messages"][2], json!({"role":"assistant","content":"hello"}));
        assert_eq!(b["messages"].as_array().unwrap().len(), 3);
    }

    #[test]
    fn other_providers_body_uses_max_tokens() {
        for id in ["gemini", "openrouter", "deepseek", "groq", "mistral", "ollama", "lmstudio", "custom"] {
            let b = build_openai_body(id, "m", 500, "S", &[json!({"role":"user","content":"x"})]);
            assert_eq!(b["max_tokens"], 500, "{id}");
            assert!(b.get("max_completion_tokens").is_none(), "{id}");
            assert_eq!(b["messages"][0]["role"], "system", "{id}");
        }
    }

    #[test]
    fn http_errors() {
        let e = http_error("Google Gemini", 401, "", Lang::En);
        assert!(e.contains("Google Gemini") && e.contains("Invalid API key"), "{e}");
        assert_eq!(e, http_error("Google Gemini", 403, r#"{"error":{"message":"x"}}"#, Lang::En));
        let e = http_error("Ollama (local)", 404, r#"{"error":{"message":"model 'x' not found"}}"#, Lang::En);
        assert!(e.contains("not found at") && e.contains("model 'x' not found"), "{e}");
        let e = http_error("Groq", 429, "", Lang::En);
        assert!(e.contains("quota") && e.contains("Groq"), "{e}");
        // Gemini returns a list with the error object
        let e = http_error("Google Gemini", 400, r#"[{"error":{"code":400,"message":"API key not valid"}}]"#, Lang::En);
        assert_eq!(e, "Error at Google Gemini (HTTP 400): API key not valid");
        assert_eq!(http_error("Groq", 500, "<html>", Lang::En), "Error at Groq (HTTP 500).");
    }

    #[test]
    fn http_errors_in_portuguese() {
        let e = http_error("Google Gemini", 401, "", Lang::PtBr);
        assert!(e.contains("Google Gemini") && e.contains("Chave de API inválida"), "{e}");
        let e = http_error("Ollama (local)", 404, r#"{"error":{"message":"model 'x' not found"}}"#, Lang::PtBr);
        assert!(e.contains("não encontrado") && e.contains("Detalhe: model 'x' not found"), "{e}");
        let e = http_error("Groq", 429, "", Lang::PtBr);
        assert!(e.contains("cota") && e.contains("Groq"), "{e}");
        assert_eq!(http_error("Groq", 500, "<html>", Lang::PtBr), "Erro em Groq (HTTP 500).");
    }

    #[test]
    fn model_list_from_data_id_sorted() {
        let v = json!({"object":"list","data":[{"id":"zeta"},{"id":"alpha"},{"id":"mid"},{"id":"alpha"}]});
        assert_eq!(parse_models(&v), vec!["alpha", "mid", "zeta"]);
    }

    #[test]
    fn model_list_from_models_name_sorted() {
        let v = json!({"models":[{"name":"models/gemini-b"},{"name":"models/gemini-a"}]});
        assert_eq!(parse_models(&v), vec!["gemini-a", "gemini-b"]);
        assert!(parse_models(&json!({"nothing":1})).is_empty());
    }
}
