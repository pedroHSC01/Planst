//! Web search without an API key: DuckDuckGo's HTML page for pages and YouTube's results page for
//! videos. It serves two callers:
//! - the `web_search` tool the AI can call (`tool_definition_*`, `run_tool`), so every provider
//!   can find real links, including models that have no search of their own;
//! - the `web_search` command, which the frontend uses to turn an auxiliary material that came
//!   without a link into the best result for its search.
use reqwest::header::{ACCEPT_LANGUAGE, USER_AGENT};
use scraper::{Html, Selector};
use serde::Serialize;
use serde_json::{json, Value};
use std::time::Duration;
use tauri::AppHandle;

use crate::i18n::{self, Lang};
use crate::tr;

/// Name of the tool, as the models see it.
pub const TOOL_NAME: &str = "web_search";
/// Results handed back to the model or the frontend.
const MAX_RESULTS: usize = 6;
/// The search pages answer a browser-like client; a bot user agent gets a captcha.
const UA: &str = "Mozilla/5.0 (X11; Linux x86_64; rv:128.0) Gecko/20100101 Firefox/128.0";

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Hit {
    pub title: String,
    pub url: String,
    /// A line about the result: the page's snippet, or channel · duration for a video.
    pub snippet: String,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Kind {
    Web,
    Video,
}

impl Kind {
    pub fn parse(s: &str) -> Kind {
        if s.trim().eq_ignore_ascii_case("video") { Kind::Video } else { Kind::Web }
    }
}

/// Description of the tool for the OpenAI-compatible APIs.
pub fn tool_definition_openai() -> Value {
    json!({ "type": "function", "function": {
        "name": TOOL_NAME,
        "description": TOOL_DESCRIPTION,
        "parameters": tool_parameters(),
    }})
}

/// Description of the tool for the Anthropic API.
pub fn tool_definition_anthropic() -> Value {
    json!({ "name": TOOL_NAME, "description": TOOL_DESCRIPTION, "input_schema": tool_parameters() })
}

const TOOL_DESCRIPTION: &str = "Search the web and get real results (title, URL, a short description). \
Use kind \"video\" to search YouTube. Use it to find working links for auxiliary materials instead of \
guessing URLs, or when the student asks for something that needs current information. Write the query \
the way a person would type it in a search engine.";

fn tool_parameters() -> Value {
    json!({
        "type": "object",
        "properties": {
            "query": { "type": "string", "description": "What to search for." },
            "kind": { "type": "string", "enum": ["web", "video"], "description": "\"web\" (default) for pages, \"video\" for YouTube videos." }
        },
        "required": ["query"]
    })
}

fn client() -> Result<reqwest::Client, reqwest::Error> {
    reqwest::Client::builder()
        .connect_timeout(Duration::from_secs(10))
        .timeout(Duration::from_secs(20))
        .build()
}

fn search_failed(lang: Lang, e: impl std::fmt::Display) -> String {
    tr!(lang, "The web search failed: {e}", "A pesquisa na web falhou: {e}")
}

/// Searches `query`. Pages come from DuckDuckGo, videos from YouTube.
pub async fn search(query: &str, kind: Kind, lang: Lang) -> Result<Vec<Hit>, String> {
    let query = query.trim();
    if query.is_empty() {
        return Err(lang.pick("Empty search.", "Pesquisa vazia.").into());
    }
    let client = client().map_err(|e| search_failed(lang, e))?;
    let accept_language = lang.pick("en-US,en;q=0.8", "pt-BR,pt;q=0.9,en;q=0.6");
    let resp = match kind {
        Kind::Web => {
            let region = lang.pick("us-en", "br-pt");
            client
                .post("https://html.duckduckgo.com/html/")
                .header(USER_AGENT, UA)
                .header(ACCEPT_LANGUAGE, accept_language)
                .form(&[("q", query), ("kl", region)])
                .send()
                .await
        }
        Kind::Video => {
            let hl = lang.pick("en", "pt-BR");
            client
                .get("https://www.youtube.com/results")
                .query(&[("search_query", query), ("hl", hl)])
                .header(USER_AGENT, UA)
                .header(ACCEPT_LANGUAGE, accept_language)
                // skips the cookie consent page shown in some countries
                .header("Cookie", "CONSENT=YES+1; SOCS=CAI")
                .send()
                .await
        }
    }
    .map_err(|e| search_failed(lang, e))?;
    let status = resp.status().as_u16();
    if status != 200 {
        return Err(search_failed(lang, format!("HTTP {status}")));
    }
    let body = resp.text().await.map_err(|e| search_failed(lang, e))?;
    let hits = match kind {
        Kind::Web => parse_duckduckgo(&body),
        Kind::Video => parse_youtube(&body),
    };
    Ok(hits.into_iter().take(MAX_RESULTS).collect())
}

/// Results of DuckDuckGo's HTML page, without ads. Links may come direct or through
/// `//duckduckgo.com/l/?uddg=<encoded url>`.
pub fn parse_duckduckgo(html: &str) -> Vec<Hit> {
    let doc = Html::parse_document(html);
    let result = Selector::parse(".result").unwrap();
    let link = Selector::parse("a.result__a").unwrap();
    let snippet = Selector::parse(".result__snippet").unwrap();
    let mut out: Vec<Hit> = Vec::new();
    for r in doc.select(&result) {
        if r.value().classes().any(|c| c == "result--ad") {
            continue;
        }
        let Some(a) = r.select(&link).next() else { continue };
        let Some(url) = a.value().attr("href").and_then(real_url) else { continue };
        if out.iter().any(|h| h.url == url) {
            continue;
        }
        let title = squash(&a.text().collect::<String>());
        let snippet = r.select(&snippet).next().map(|s| squash(&s.text().collect::<String>())).unwrap_or_default();
        out.push(Hit { title: if title.is_empty() { url.clone() } else { title }, url, snippet });
    }
    out
}

/// The target of a result link: direct http(s), or the `uddg` parameter of a redirect. Ads
/// (`duckduckgo.com/y.js`) and other internal links give `None`.
fn real_url(href: &str) -> Option<String> {
    let href = href.trim();
    let absolute = if href.starts_with("//") { format!("https:{href}") } else { href.to_string() };
    let url = reqwest::Url::parse(&absolute).ok()?;
    let host = url.host_str().unwrap_or("");
    if host.ends_with("duckduckgo.com") {
        if url.path() != "/l/" {
            return None;
        }
        let target = url.query_pairs().find(|(k, _)| k == "uddg")?.1.to_string();
        return real_url(&target);
    }
    matches!(url.scheme(), "http" | "https").then(|| url.to_string())
}

/// Videos of YouTube's results page: the `videoRenderer` objects inside `ytInitialData`.
pub fn parse_youtube(html: &str) -> Vec<Hit> {
    let Some(data) = yt_initial_data(html) else { return Vec::new() };
    let mut renderers = Vec::new();
    collect_video_renderers(&data, &mut renderers);
    let mut out: Vec<Hit> = Vec::new();
    for v in renderers {
        let Some(id) = v["videoId"].as_str().filter(|id| id.len() == 11) else { continue };
        let url = format!("https://www.youtube.com/watch?v={id}");
        if out.iter().any(|h| h.url == url) {
            continue;
        }
        let title = runs_text(&v["title"]);
        let channel = runs_text(&v["ownerText"]);
        let length = v["lengthText"]["simpleText"].as_str().unwrap_or("");
        let snippet = [channel.as_str(), length].iter().filter(|s| !s.is_empty()).copied().collect::<Vec<_>>().join(" · ");
        out.push(Hit { title: if title.is_empty() { url.clone() } else { title }, url, snippet });
    }
    out
}

fn yt_initial_data(html: &str) -> Option<Value> {
    let marker = html.find("ytInitialData")?;
    let start = marker + html[marker..].find('{')?;
    // the object ends at the first `;</script>` after it
    let end = start + html[start..].find(";</script>")?;
    serde_json::from_str(&html[start..end]).ok()
}

fn collect_video_renderers<'a>(v: &'a Value, out: &mut Vec<&'a Value>) {
    match v {
        Value::Object(map) => {
            if let Some(r) = map.get("videoRenderer") {
                out.push(r);
            }
            map.values().for_each(|x| collect_video_renderers(x, out));
        }
        Value::Array(a) => a.iter().for_each(|x| collect_video_renderers(x, out)),
        _ => {}
    }
}

fn runs_text(v: &Value) -> String {
    if let Some(s) = v["simpleText"].as_str() {
        return squash(s);
    }
    squash(&v["runs"].as_array().map(|a| a.iter().filter_map(|r| r["text"].as_str()).collect::<String>()).unwrap_or_default())
}

fn squash(s: &str) -> String {
    s.split_whitespace().collect::<Vec<_>>().join(" ")
}

/// Runs a `web_search` tool call and returns the text handed back to the model: the results as
/// JSON, or an error the model can read and work around.
pub async fn run_tool(input: &Value, lang: Lang) -> String {
    let query = input["query"].as_str().unwrap_or("").to_string();
    let kind = Kind::parse(input["kind"].as_str().unwrap_or("web"));
    tool_result_text(&query, search(&query, kind, lang).await)
}

pub fn tool_result_text(query: &str, result: Result<Vec<Hit>, String>) -> String {
    match result {
        Ok(hits) if hits.is_empty() => json!({ "query": query, "results": [], "note": "No results. Try other words." }).to_string(),
        Ok(hits) => json!({ "query": query, "results": hits }).to_string(),
        Err(e) => json!({ "query": query, "error": e, "note": "Search is unavailable right now: answer without it and leave `url` out." }).to_string(),
    }
}

/// Searches for the frontend: `kind` is "web" or "video".
#[tauri::command]
pub async fn web_search(app: AppHandle, query: String, kind: Option<String>) -> Result<Vec<Hit>, String> {
    let lang = i18n::current(&app);
    search(&query, Kind::parse(kind.as_deref().unwrap_or("web")), lang).await
}

#[cfg(test)]
mod tests {
    use super::*;

    const DDG: &str = r#"<html><body><div id="links" class="results">
      <div class="result results_links result--ad"><div class="result__body">
        <h2 class="result__title"><a class="result__a" href="https://duckduckgo.com/y.js?ad_domain=x.com&u3=abc">Ad</a></h2>
      </div></div>
      <div class="result results_links results_links_deep web-result "><div class="links_main result__body">
        <h2 class="result__title"><a rel="nofollow" class="result__a" href="https://create.roblox.com/docs/luau">Luau | Documentation - Roblox   Creator Hub</a></h2>
        <a class="result__snippet" href="https://create.roblox.com/docs/luau">Luau is the <b>scripting</b> language.</a>
      </div></div>
      <div class="result results_links web-result"><div class="result__body">
        <h2 class="result__title"><a class="result__a" href="//duckduckgo.com/l/?uddg=https%3A%2F%2Fpt.wikipedia.org%2Fwiki%2FLua_(linguagem_de_programa%C3%A7%C3%A3o)&rut=x">Lua (linguagem)</a></h2>
      </div></div>
      <div class="result web-result"><div class="result__body">
        <h2 class="result__title"><a class="result__a" href="https://create.roblox.com/docs/luau">Duplicate</a></h2>
      </div></div>
    </div></body></html>"#;

    #[test]
    fn duckduckgo_results_skip_ads_and_unwrap_redirects() {
        let hits = parse_duckduckgo(DDG);
        assert_eq!(hits.len(), 2, "{hits:?}");
        assert_eq!(hits[0].url, "https://create.roblox.com/docs/luau");
        assert_eq!(hits[0].title, "Luau | Documentation - Roblox Creator Hub");
        assert_eq!(hits[0].snippet, "Luau is the scripting language.");
        assert_eq!(hits[1].url, "https://pt.wikipedia.org/wiki/Lua_(linguagem_de_programa%C3%A7%C3%A3o)");
        assert_eq!(hits[1].snippet, "");
    }

    #[test]
    fn only_real_links_are_kept() {
        assert_eq!(real_url("https://example.com/a?b=1").as_deref(), Some("https://example.com/a?b=1"));
        assert_eq!(real_url("https://duckduckgo.com/y.js?u3=x"), None);
        assert_eq!(real_url("/html/?q=next"), None);
        assert_eq!(real_url("javascript:alert(1)"), None);
        assert_eq!(real_url("//duckduckgo.com/l/?uddg=javascript%3Aalert(1)"), None);
    }

    #[test]
    fn youtube_videos_come_from_yt_initial_data() {
        let data = json!({"contents": {"sectionListRenderer": {"contents": [
            {"itemSectionRenderer": {"contents": [
                {"adSlotRenderer": {}},
                {"videoRenderer": {"videoId": "D2wh4Kp_tjA",
                    "title": {"runs": [{"text": "Programação básica com "}, {"text": "#LUA"}]},
                    "ownerText": {"runs": [{"text": "Dev2Blox"}]}, "lengthText": {"simpleText": "25:01"}}},
                {"videoRenderer": {"videoId": "short"}},
                {"videoRenderer": {"videoId": "eyTMzEQzdc0", "title": {"simpleText": "Primeiros passos"}}}
            ]}}
        ]}}});
        let html = format!("<script>var ytInitialData = {data};</script><script>var other = 1;</script>");
        let hits = parse_youtube(&html);
        assert_eq!(hits.len(), 2, "{hits:?}");
        assert_eq!(hits[0], Hit {
            title: "Programação básica com #LUA".into(),
            url: "https://www.youtube.com/watch?v=D2wh4Kp_tjA".into(),
            snippet: "Dev2Blox · 25:01".into(),
        });
        assert_eq!(hits[1].title, "Primeiros passos");
        assert_eq!(hits[1].snippet, "");
        assert!(parse_youtube("<html>no data</html>").is_empty());
    }

    #[test]
    fn tool_results_are_json_the_model_can_read() {
        let ok = tool_result_text("lua", Ok(vec![Hit { title: "T".into(), url: "https://a.b".into(), snippet: "".into() }]));
        let v: Value = serde_json::from_str(&ok).unwrap();
        assert_eq!(v["results"][0]["url"], "https://a.b");
        let none: Value = serde_json::from_str(&tool_result_text("x", Ok(vec![]))).unwrap();
        assert_eq!(none["results"], json!([]));
        let err: Value = serde_json::from_str(&tool_result_text("x", Err("offline".into()))).unwrap();
        assert_eq!(err["error"], "offline");
    }

    #[test]
    fn kinds_and_definitions() {
        assert_eq!(Kind::parse("video"), Kind::Video);
        assert_eq!(Kind::parse("VIDEO "), Kind::Video);
        assert_eq!(Kind::parse("web"), Kind::Web);
        assert_eq!(Kind::parse(""), Kind::Web);
        assert_eq!(tool_definition_openai()["function"]["name"], TOOL_NAME);
        assert_eq!(tool_definition_anthropic()["input_schema"]["required"][0], "query");
    }

    /// Hits DuckDuckGo and YouTube for real: `cargo test -- --ignored live_search`.
    #[tokio::test]
    #[ignore]
    async fn live_search() {
        let web = search("documentação roblox luau scripts", Kind::Web, Lang::PtBr).await.unwrap();
        assert!(!web.is_empty());
        println!("web: {web:#?}");
        let videos = search("lua roblox tutorial iniciante", Kind::Video, Lang::PtBr).await.unwrap();
        assert!(videos.iter().all(|v| v.url.starts_with("https://www.youtube.com/watch?v=")));
        println!("videos: {videos:#?}");
    }
}
