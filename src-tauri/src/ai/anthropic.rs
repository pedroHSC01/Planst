//! `kind: anthropic`: `POST {baseUrl}/v1/messages` with SSE.

use serde_json::{json, Value};
use std::time::Duration;
use tauri::AppHandle;

use super::sse::{SseMessage, StreamEvent};
use super::{
    emit_done, emit_error, emit_tool, error_detail, http_client, join_round, mark_no_tools, parse_tool_input, preflight_http,
    refuses_tools, run_tool, stream_round, tools_enabled, with_detail, Resolved, Round, RoundParser, ToolCall, MAX_TOOL_ROUNDS,
};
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

/// The body of one round: the earlier rounds' messages (`extra`) after the conversation, and the
/// tool only when the model may still call it.
pub fn build_round_body(r: &Resolved, system: &str, messages: &[Value], extra: &[Value], offer_tools: bool) -> Value {
    let mut all: Vec<Value> = messages.to_vec();
    all.extend(extra.iter().cloned());
    let mut body = build_body(&r.model, r.max_tokens, system, &all);
    if offer_tools {
        body["tools"] = json!([crate::search::tool_definition_anthropic()]);
    }
    body
}

/// The assistant turn that asked for the tools and the user turn with their results.
pub fn tool_messages(text: &str, calls: &[ToolCall], results: &[String]) -> Vec<Value> {
    let mut content: Vec<Value> = Vec::new();
    if !text.is_empty() {
        content.push(json!({ "type": "text", "text": text }));
    }
    content.extend(calls.iter().map(|c| json!({ "type": "tool_use", "id": c.id, "name": c.name, "input": c.input })));
    let results: Vec<Value> = calls
        .iter()
        .zip(results)
        .map(|(c, res)| json!({ "type": "tool_result", "tool_use_id": c.id, "content": res }))
        .collect();
    vec![json!({ "role": "assistant", "content": content }), json!({ "role": "user", "content": results })]
}

/// Parser of one round: text through `map_event`; `tool_use` blocks are collected and the round
/// ends as `ToolUse` when the message stops for them.
#[derive(Default)]
pub struct Parser {
    calls: Vec<(String, String, String)>, // id, name, input JSON as it arrives
    current: Option<usize>,
    wants_tools: bool,
}

impl RoundParser for Parser {
    fn event(&mut self, m: &SseMessage, lang: Lang) -> StreamEvent {
        let Ok(v) = serde_json::from_str::<Value>(&m.data) else { return StreamEvent::Ignore };
        let ty = v.get("type").and_then(|t| t.as_str()).unwrap_or(&m.event);
        match ty {
            "content_block_start" => {
                let b = &v["content_block"];
                self.current = None;
                if b["type"] == "tool_use" {
                    let name = b["name"].as_str().unwrap_or("").to_string();
                    let id = b["id"].as_str().unwrap_or("").to_string();
                    self.calls.push((id, name, String::new()));
                    self.current = Some(self.calls.len() - 1);
                }
                StreamEvent::Ignore
            }
            "content_block_delta" if v["delta"]["type"] == "input_json_delta" => {
                if let (Some(i), Some(part)) = (self.current, v["delta"]["partial_json"].as_str()) {
                    self.calls[i].2.push_str(part);
                }
                StreamEvent::Ignore
            }
            "message_delta" => {
                if v["delta"]["stop_reason"] == "tool_use" {
                    self.wants_tools = true;
                }
                StreamEvent::Ignore
            }
            "message_stop" if self.wants_tools && !self.calls.is_empty() => StreamEvent::ToolUse,
            _ => map_event(m, lang),
        }
    }

    fn take_calls(&mut self) -> Vec<ToolCall> {
        std::mem::take(&mut self.calls)
            .into_iter()
            .map(|(id, name, input)| ToolCall { id, name, input: parse_tool_input(&input) })
            .collect()
    }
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
    let mut tools = tools_enabled(r);
    let mut extra: Vec<Value> = Vec::new();
    let mut acc = String::new();
    let mut round = 0;
    loop {
        let offer_tools = tools && round < MAX_TOOL_ROUNDS;
        let body = build_round_body(r, system, messages, &extra, offer_tools);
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
            if offer_tools && extra.is_empty() && status != 401 && refuses_tools(status, &text) {
                mark_no_tools(r);
                tools = false;
                continue;
            }
            return emit_error(app, id, &http_error(label, status, &text, lang));
        }
        let mut parser = Parser::default();
        match stream_round(app, id, label, lang, resp, &mut parser, false).await {
            None => return,
            Some(Round::Done(text)) => {
                join_round(app, id, &mut acc, &text);
                return emit_done(app, id, &acc);
            }
            Some(Round::Tools(text, calls)) => {
                join_round(app, id, &mut acc, &text);
                let mut results = Vec::new();
                for c in &calls {
                    emit_tool(app, id, c);
                    results.push(run_tool(c, lang).await);
                }
                extra.extend(tool_messages(&text, &calls, &results));
                round += 1;
            }
        }
    }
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
    fn tool_use_round() {
        let stream = concat!(
            "event: message_start\ndata: {\"type\":\"message_start\",\"message\":{}}\n\n",
            "event: content_block_start\ndata: {\"type\":\"content_block_start\",\"index\":0,\"content_block\":{\"type\":\"text\",\"text\":\"\"}}\n\n",
            "event: content_block_delta\ndata: {\"type\":\"content_block_delta\",\"index\":0,\"delta\":{\"type\":\"text_delta\",\"text\":\"Searching.\"}}\n\n",
            "event: content_block_start\ndata: {\"type\":\"content_block_start\",\"index\":1,\"content_block\":{\"type\":\"tool_use\",\"id\":\"toolu_1\",\"name\":\"web_search\",\"input\":{}}}\n\n",
            "event: content_block_delta\ndata: {\"type\":\"content_block_delta\",\"index\":1,\"delta\":{\"type\":\"input_json_delta\",\"partial_json\":\"{\\\"query\\\": \\\"lu\"}}\n\n",
            "event: content_block_delta\ndata: {\"type\":\"content_block_delta\",\"index\":1,\"delta\":{\"type\":\"input_json_delta\",\"partial_json\":\"a\\\", \\\"kind\\\": \\\"video\\\"}\"}}\n\n",
            "event: message_delta\ndata: {\"type\":\"message_delta\",\"delta\":{\"stop_reason\":\"tool_use\"}}\n\n",
            "event: message_stop\ndata: {\"type\":\"message_stop\"}\n\n",
        );
        let mut sse = SseParser::default();
        let mut p = Parser::default();
        let evs: Vec<StreamEvent> = sse.feed(stream.as_bytes()).iter().map(|m| p.event(m, Lang::En)).filter(|e| *e != StreamEvent::Ignore).collect();
        assert_eq!(evs, vec![StreamEvent::Chunk("Searching.".into()), StreamEvent::ToolUse]);
        assert_eq!(p.take_calls(), vec![ToolCall { id: "toolu_1".into(), name: "web_search".into(), input: json!({"query": "lua", "kind": "video"}) }]);

        // without tool_use the same parser ends the round as done
        let mut p = Parser::default();
        let m = SseMessage { event: "message_stop".into(), data: "{\"type\":\"message_stop\"}".into() };
        assert_eq!(p.event(&m, Lang::En), StreamEvent::Done);
    }

    #[test]
    fn tool_turns_follow_the_conversation() {
        let calls = vec![ToolCall { id: "toolu_1".into(), name: "web_search".into(), input: json!({"query": "q"}) }];
        let extra = tool_messages("Let me check.", &calls, &["R".to_string()]);
        assert_eq!(extra[0], json!({"role": "assistant", "content": [
            {"type": "text", "text": "Let me check."},
            {"type": "tool_use", "id": "toolu_1", "name": "web_search", "input": {"query": "q"}}]}));
        assert_eq!(extra[1], json!({"role": "user", "content": [{"type": "tool_result", "tool_use_id": "toolu_1", "content": "R"}]}));
        let s = crate::settings::Settings { language: "en".into(), ..Default::default() };
        let r = super::super::resolve(&s, "anthropic", "");
        let b = build_round_body(&r, "S", &[json!({"role": "user", "content": "hi"})], &extra, true);
        assert_eq!(b["messages"].as_array().unwrap().len(), 3);
        assert_eq!(b["tools"][0]["name"], "web_search");
        assert!(build_round_body(&r, "S", &[], &[], false).get("tools").is_none());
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
