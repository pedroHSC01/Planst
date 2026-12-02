//! `kind: anthropic`: `POST {baseUrl}/v1/messages` with SSE.

use serde_json::{json, Value};
use std::time::Duration;
use tauri::AppHandle;

use super::sse::{SseMessage, StreamEvent};
use super::{emit_error, error_detail, http_client, preflight_http, stream_sse, with_detail, Resolved};
use crate::i18n::Lang;
use crate::tr;

const VERSION: &str = "2023-06-01";

/// Request body. The `system` carries `cache_control` to take advantage of prompt caching.
pub fn build_body(model: &str, max_tokens: u32, system: &str, messages: &[Value]) -> Value {
    json!({
        "model": model,
        "max_tokens": max_tokens,
        "stream": true,
        "system": [{ "type": "text", "text": system, "cache_control": { "type": "ephemeral" } }],
        "messages": messages,
    })
}

/// Interprets one SSE message from the Anthropic API.
pub fn map_event(m: &SseMessage, lang: Lang) -> StreamEvent {
    let Ok(v) = serde_json::from_str::<Value>(&m.data) else { return StreamEvent::Ignore };
    let ty = v.get("type").and_then(|t| t.as_str()).unwrap_or(&m.event);
    match ty {
        "content_block_delta" if v["delta"]["type"] == "text_delta" => {
            StreamEvent::Chunk(v["delta"]["text"].as_str().unwrap_or("").to_string())
        }
        "message_stop" => StreamEvent::Done,
        "error" => StreamEvent::Error(
            v["error"]["message"]
                .as_str()
                .unwrap_or(lang.pick("Unknown API error.", "Erro desconhecido da API."))
                .to_string(),
        ),
        _ => StreamEvent::Ignore,
    }
}

pub fn http_error(label: &str, status: u16, body: &str, lang: Lang) -> String {
    let detail = error_detail(body);
    let with = |msg: String| with_detail(lang, msg, &detail);
    match status {
        401 => tr!(
            lang,
            "Invalid API key or no permission at {label}. Check the key in Settings.",
            "Chave de API inválida ou sem permissão em {label}. Confira a chave nas Configurações."
        ),
        403 => with(tr!(
            lang,
            "The API key has no permission at {label} for this operation.",
            "A chave de API não tem permissão em {label} para esta operação."
        )),
        404 => with(tr!(
            lang,
            "Model or address not found at {label}. Check the model in Settings.",
            "Modelo ou endereço não encontrado em {label}. Confira o modelo nas Configurações."
        )),
        429 => with(tr!(
            lang,
            "Request limit reached at {label}. Wait a moment and try again.",
            "Limite de requisições de {label} atingido. Aguarde um pouco e tente de novo."
        )),
        529 => tr!(
            lang,
            "{label} is overloaded right now. Try again in a moment.",
            "{label} está sobrecarregado no momento. Tente de novo em instantes."
        ),
        _ if !detail.is_empty() => tr!(lang, "Error at {label} (HTTP {status}): {detail}", "Erro em {label} (HTTP {status}): {detail}"),
        _ => tr!(lang, "Error at {label} (HTTP {status}).", "Erro em {label} (HTTP {status})."),
    }
}

fn connect_error(label: &str, e: &reqwest::Error, lang: Lang) -> String {
    tr!(
        lang,
        "Could not connect to {label}. Check your internet connection. ({e})",
        "Não consegui conectar a {label}. Verifique sua internet. ({e})"
    )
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
    let body = build_body(&r.model, r.max_tokens, system, messages);
    let resp = match client
        .post(format!("{}/v1/messages", r.base_url))
        .header("x-api-key", &r.api_key)
        .header("anthropic-version", VERSION)
        .header("content-type", "application/json")
        .json(&body)
        .send()
        .await
    {
        Ok(resp) => resp,
        Err(e) => return emit_error(app, id, &connect_error(label, &e, lang)),
    };
    let status = resp.status().as_u16();
    if status != 200 {
        let text = resp.text().await.unwrap_or_default();
        return emit_error(app, id, &http_error(label, status, &text, lang));
    }
    stream_sse(app, id, label, lang, resp, map_event, false).await;
}

/// `data[].id` from the `GET /v1/models` response, in alphabetical order.
pub fn parse_models(body: &Value) -> Vec<String> {
    let mut v: Vec<String> = body["data"]
        .as_array()
        .map(|a| a.iter().filter_map(|m| m["id"].as_str()).map(String::from).collect())
        .unwrap_or_default();
    v.sort();
    v.dedup();
    v
}

pub async fn list_models(r: &Resolved) -> Result<Vec<String>, String> {
    let (label, lang) = (r.label(), r.lang);
    if r.api_key.is_empty() {
        return Err(tr!(
            lang,
            "The API key for {label} is missing. Enter the key in Settings and save.",
            "Falta a chave de API para {label}. Informe a chave nas Configurações e salve."
        ));
    }
    let resp = http_client(lang)?
        .get(format!("{}/v1/models?limit=1000", r.base_url))
        .header("x-api-key", &r.api_key)
        .header("anthropic-version", VERSION)
        .timeout(Duration::from_secs(20))
        .send()
        .await
        .map_err(|e| connect_error(label, &e, lang))?;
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
    use crate::settings::anthropic_model;

    fn events(chunks: &[&[u8]]) -> Vec<StreamEvent> {
        let mut p = SseParser::default();
        chunks.iter().flat_map(|c| p.feed(c)).map(|m| map_event(&m, Lang::En)).collect()
    }

    #[test]
    fn basic_sse() {
        let a = "event: content_block_delta\ndata: {\"type\":\"content_block_delta\",\"index\":0,\"delta\":{\"type\":\"text_delta\",\"text\":\"Hi\"}}\n\nevent: message_st";
        let b: &[u8] = b"op\ndata: {\"type\":\"message_stop\"}\n\n";
        assert_eq!(events(&[a.as_bytes(), b]), vec![StreamEvent::Chunk("Hi".into()), StreamEvent::Done]);
    }

    #[test]
    fn sse_error_and_ping() {
        let evs = events(&[
            b"event: ping\ndata: {\"type\":\"ping\"}\n\nevent: error\r\ndata: {\"type\":\"error\",\"error\":{\"type\":\"overloaded_error\",\"message\":\"Overloaded\"}}\r\n\r\n",
        ]);
        assert_eq!(evs, vec![StreamEvent::Ignore, StreamEvent::Error("Overloaded".into())]);
    }

    #[test]
    fn sse_error_without_message_uses_the_language() {
        let m = SseMessage { event: "error".into(), data: r#"{"type":"error","error":{}}"#.into() };
        assert_eq!(map_event(&m, Lang::En), StreamEvent::Error("Unknown API error.".into()));
        assert_eq!(map_event(&m, Lang::PtBr), StreamEvent::Error("Erro desconhecido da API.".into()));
    }

    #[test]
    fn model_aliases() {
        assert_eq!(anthropic_model("sonnet"), "claude-sonnet-5-5");
        assert_eq!(anthropic_model("opus"), "claude-opus-5-5");
        assert_eq!(anthropic_model("haiku"), "claude-haiku-5-5");
        assert_eq!(anthropic_model("x-y"), "x-y");
    }

    #[test]
    fn body_with_cache_control() {
        let msgs = vec![json!({"role":"user","content":"hi"})];
        let b = build_body("claude-sonnet-5-5", 1000, "SYS", &msgs);
        assert_eq!(b["model"], "claude-sonnet-5-5");
        assert_eq!(b["max_tokens"], 1000);
        assert_eq!(b["stream"], true);
        assert_eq!(b["system"][0]["text"], "SYS");
        assert_eq!(b["system"][0]["cache_control"]["type"], "ephemeral");
        assert_eq!(b["messages"], json!(msgs));
    }

    #[test]
    fn http_errors_name_the_provider() {
        let e = http_error("Anthropic API", 401, "", Lang::En);
        assert!(e.contains("Anthropic API") && e.contains("Invalid API key"), "{e}");
        let e = http_error("Anthropic API", 429, r#"{"error":{"message":"too many"}}"#, Lang::En);
        assert!(e.contains("Request limit") && e.contains("Detail: too many"), "{e}");
        assert!(http_error("Anthropic API", 529, "", Lang::En).contains("overloaded"));
        assert_eq!(http_error("Anthropic API", 500, "", Lang::En), "Error at Anthropic API (HTTP 500).");
    }

    #[test]
    fn http_errors_in_portuguese() {
        let e = http_error("API da Anthropic", 401, "", Lang::PtBr);
        assert!(e.contains("API da Anthropic") && e.contains("inválida"), "{e}");
        let e = http_error("API da Anthropic", 429, r#"{"error":{"message":"muitas"}}"#, Lang::PtBr);
        assert!(e.contains("Limite") && e.contains("Detalhe: muitas"), "{e}");
        assert!(http_error("API da Anthropic", 529, "", Lang::PtBr).contains("sobrecarregado"));
        assert_eq!(http_error("API da Anthropic", 500, "", Lang::PtBr), "Erro em API da Anthropic (HTTP 500).");
    }

    #[test]
    fn sorted_model_list() {
        let v = json!({"data":[{"id":"claude-sonnet-5-5"},{"id":"claude-haiku-5-5"},{"id":"claude-sonnet-5-5"},{"name":"x"}]});
        assert_eq!(parse_models(&v), vec!["claude-haiku-5-5", "claude-sonnet-5-5"]);
        assert!(parse_models(&json!({})).is_empty());
    }
}
