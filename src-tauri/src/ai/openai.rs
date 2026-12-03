//! `kind: openai`: `POST {baseUrl}/chat/completions` with SSE in the OpenAI format.
//! Serves OpenAI, Gemini, OpenRouter, DeepSeek, Groq, Mistral, Ollama, LM Studio and compatible servers.

use serde_json::{json, Value};
use std::time::Duration;
use tauri::AppHandle;

use super::sse::{SseMessage, StreamEvent};
use super::{
    content_text, emit_done, emit_error, emit_tool, error_detail, http_client, join_round, mark_no_tools, parse_tool_input,
    preflight_http, refuses_tools, run_tool, stream_round, tools_enabled, with_detail, Resolved, Round, RoundParser, ToolCall,
    MAX_TOOL_ROUNDS,
};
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

/// The body of one round of a conversation with tools: the earlier rounds' messages (`extra`) go
/// after the conversation, and `tools` only when the model may still call them.
pub fn build_round_body(r: &Resolved, system: &str, messages: &[Value], extra: &[Value], offer_tools: bool) -> Value {
    let mut body = build_openai_body(r.preset.id, &r.model, r.max_tokens, system, messages);
    if let Some(all) = body["messages"].as_array_mut() {
        all.extend(extra.iter().cloned());
    }
    if offer_tools {
        body["tools"] = json!([crate::search::tool_definition_openai()]);
    }
    body
}

/// The assistant message that asked for the tools, and one `tool` message per result.
pub fn tool_messages(text: &str, calls: &[ToolCall], results: &[String]) -> Vec<Value> {
    let tool_calls: Vec<Value> = calls
        .iter()
        .map(|c| json!({ "id": c.id, "type": "function", "function": { "name": c.name, "arguments": c.input.to_string() } }))
        .collect();
    let content = if text.is_empty() { Value::Null } else { Value::from(text) };
    let mut out = vec![json!({ "role": "assistant", "content": content, "tool_calls": tool_calls })];
    for (c, res) in calls.iter().zip(results) {
        out.push(json!({ "role": "tool", "tool_call_id": c.id, "content": res }));
    }
    out
}

/// A tool call being streamed: `delta.tool_calls[i]` brings the id and name first, then the
/// arguments in pieces.
#[derive(Default)]
struct PartialCall {
    id: String,
    name: String,
    args: String,
}

/// Parser of one round: text through `map_event`, tool calls collected by `index`.
#[derive(Default)]
pub struct Parser {
    calls: Vec<PartialCall>,
}

impl RoundParser for Parser {
    fn event(&mut self, m: &SseMessage, lang: Lang) -> StreamEvent {
        if let Ok(v) = serde_json::from_str::<Value>(m.data.trim()) {
            if let Some(list) = v["choices"][0]["delta"]["tool_calls"].as_array() {
                for (n, tc) in list.iter().enumerate() {
                    let i = tc["index"].as_u64().map(|i| i as usize).unwrap_or(n);
                    while self.calls.len() <= i {
                        self.calls.push(PartialCall::default());
                    }
                    let c = &mut self.calls[i];
                    if let Some(id) = tc["id"].as_str().filter(|s| !s.is_empty()) {
                        c.id = id.to_string();
                    }
                    if let Some(name) = tc["function"]["name"].as_str().filter(|s| !s.is_empty()) {
                        c.name = name.to_string();
                    }
                    match &tc["function"]["arguments"] {
                        Value::String(a) => c.args.push_str(a),
                        Value::Object(_) => c.args = tc["function"]["arguments"].to_string(),
                        _ => {}
                    }
                }
            }
        }
        match map_event(m, lang) {
            StreamEvent::Done if self.calls.iter().any(|c| !c.name.is_empty()) => StreamEvent::ToolUse,
            other => other,
        }
    }

    fn take_calls(&mut self) -> Vec<ToolCall> {
        std::mem::take(&mut self.calls)
            .into_iter()
            .enumerate()
            .filter(|(_, c)| !c.name.is_empty())
            .map(|(i, c)| ToolCall {
                id: if c.id.is_empty() { format!("call_{i}") } else { c.id },
                name: c.name,
                input: parse_tool_input(&c.args),
            })
            .collect()
    }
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
    let mut tools = tools_enabled(r);
    let mut extra: Vec<Value> = Vec::new();
    let mut acc = String::new();
    let mut round = 0;
    loop {
        let offer_tools = tools && round < MAX_TOOL_ROUNDS;
        let body = build_round_body(r, system, messages, &extra, offer_tools);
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
            if offer_tools && extra.is_empty() && refuses_tools(status, &text) {
                // this model can't take tools: answer without them, and don't offer them again
                mark_no_tools(r);
                tools = false;
                continue;
            }
            return emit_error(app, id, &http_error(label, status, &text, lang));
        }
        let mut parser = Parser::default();
        match stream_round(app, id, label, lang, resp, &mut parser, true).await {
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

    fn round(chunks: &[&str]) -> (Vec<StreamEvent>, Vec<ToolCall>) {
        let mut sse = SseParser::default();
        let mut p = Parser::default();
        let evs = chunks.iter().flat_map(|c| sse.feed(c.as_bytes())).map(|m| p.event(&m, Lang::En)).collect();
        (evs, p.take_calls())
    }

    #[test]
    fn streamed_tool_calls_are_put_together() {
        let (evs, calls) = round(&[
            "data: {\"choices\":[{\"delta\":{\"content\":\"Let me look.\"}}]}\n\n",
            "data: {\"choices\":[{\"delta\":{\"tool_calls\":[{\"index\":0,\"id\":\"call_a\",\"type\":\"function\",\"function\":{\"name\":\"web_search\",\"arguments\":\"\"}}]}}]}\n\n",
            "data: {\"choices\":[{\"delta\":{\"tool_calls\":[{\"index\":0,\"function\":{\"arguments\":\"{\\\"query\\\": \\\"lua\"}}]}}]}\n\n",
            "data: {\"choices\":[{\"delta\":{\"tool_calls\":[{\"index\":0,\"function\":{\"arguments\":\" roblox\\\"}\"}}]}}]}\n\n",
            "data: {\"choices\":[{\"delta\":{},\"finish_reason\":\"tool_calls\"}]}\n\n",
            "data: [DONE]\n\n",
        ]);
        assert_eq!(evs.first(), Some(&StreamEvent::Chunk("Let me look.".into())));
        assert_eq!(evs.last(), Some(&StreamEvent::ToolUse));
        assert_eq!(calls, vec![ToolCall { id: "call_a".into(), name: "web_search".into(), input: json!({"query": "lua roblox"}) }]);
    }

    #[test]
    fn a_round_without_tools_ends_as_done() {
        let (evs, calls) = round(&["data: {\"choices\":[{\"delta\":{\"content\":\"Hi\"}}]}\n\n", "data: [DONE]\n\n"]);
        assert_eq!(evs, vec![StreamEvent::Chunk("Hi".into()), StreamEvent::Done]);
        assert!(calls.is_empty());
    }

    #[test]
    fn whole_tool_calls_without_id_or_with_object_arguments() {
        // Gemini sends the call in one piece; some servers send no id or the arguments as an object
        let (_, calls) = round(&[
            "data: {\"choices\":[{\"delta\":{\"tool_calls\":[{\"function\":{\"name\":\"web_search\",\"arguments\":{\"query\":\"x\",\"kind\":\"video\"}}}]}}]}\n\n",
        ]);
        assert_eq!(calls, vec![ToolCall { id: "call_0".into(), name: "web_search".into(), input: json!({"query": "x", "kind": "video"}) }]);
    }

    #[test]
    fn round_bodies_offer_tools_and_carry_earlier_rounds() {
        let s = crate::settings::Settings { language: "en".into(), ..Default::default() };
        let r = super::super::resolve(&s, "ollama", "llama3.2");
        let calls = vec![ToolCall { id: "c1".into(), name: "web_search".into(), input: json!({"query": "q"}) }];
        let extra = tool_messages("", &calls, &["{\"results\":[]}".to_string()]);
        let b = build_round_body(&r, "S", &[json!({"role":"user","content":"hi"})], &extra, true);
        assert_eq!(b["tools"][0]["function"]["name"], "web_search");
        let msgs = b["messages"].as_array().unwrap();
        assert_eq!(msgs.len(), 4);
        assert_eq!(msgs[2]["role"], "assistant");
        assert_eq!(msgs[2]["content"], Value::Null);
        assert_eq!(msgs[2]["tool_calls"][0]["function"]["arguments"], "{\"query\":\"q\"}");
        assert_eq!(msgs[3], json!({"role": "tool", "tool_call_id": "c1", "content": "{\"results\":[]}"}));
        assert!(build_round_body(&r, "S", &[], &[], false).get("tools").is_none());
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

    /// The tool loop against a real OpenAI-compatible server (Ollama on this machine):
    /// `PLANST_OLLAMA_MODEL=<model> cargo test -- --ignored live_tool_loop --nocapture`.
    #[tokio::test]
    #[ignore]
    async fn live_tool_loop() {
        use futures_util::StreamExt;
        let model = std::env::var("PLANST_OLLAMA_MODEL").unwrap_or_else(|_| "lfm3:latest".into());
        let s = crate::settings::Settings { language: "pt-BR".into(), ..Default::default() };
        let mut r = super::super::resolve(&s, "ollama", &model);
        r.web_search = true;
        let system = "You help students. When you need a link, call the web_search tool and use a URL from its results.";
        let msgs = vec![json!({"role": "user", "content": "Find the official Roblox Luau documentation and give me its URL."})];
        let client = reqwest::Client::new();
        let mut extra: Vec<Value> = Vec::new();
        for round in 0..3 {
            let body = build_round_body(&r, system, &msgs, &extra, round < 2);
            let resp = client.post(format!("{}/chat/completions", r.base_url)).json(&body).send().await.unwrap();
            let status = resp.status().as_u16();
            if status != 200 {
                let text = resp.text().await.unwrap();
                println!("HTTP {status}: {text}\nrefuses_tools = {}", super::super::refuses_tools(status, &text));
                return;
            }
            let mut sse = SseParser::default();
            let mut p = Parser::default();
            let mut text = String::new();
            let mut end = None;
            let mut stream = resp.bytes_stream();
            while let Some(b) = stream.next().await {
                for m in sse.feed(&b.unwrap()) {
                    match p.event(&m, Lang::En) {
                        StreamEvent::Chunk(t) => text.push_str(&t),
                        StreamEvent::Ignore => {}
                        e => end = Some(e),
                    }
                }
            }
            let calls = p.take_calls();
            println!("round {round}: end={end:?} text={text:?} calls={calls:?}");
            if calls.is_empty() {
                return;
            }
            let mut results = Vec::new();
            for c in &calls {
                results.push(super::super::run_tool(c, Lang::PtBr).await);
            }
            println!("  results: {}", &results[0][..results[0].len().min(300)]);
            extra.extend(tool_messages(&text, &calls, &results));
        }
    }
}
