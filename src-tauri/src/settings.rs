use serde::{Deserialize, Serialize};
use serde_json::{json, Map, Value};
use std::collections::BTreeMap;
use std::fs;
use tauri::AppHandle;

use crate::ai::catalog;
use crate::i18n::{Lang, LANG_EN, LANG_PT_BR, LANG_SYSTEM};
use crate::storage::data_dir;
use crate::tr;

const DEFAULT_MAX_TOKENS: u32 = 16000;

/// Settings of one provider. Every field is optional (empty string = not set).
#[derive(Serialize, Deserialize, Clone, Debug, Default, PartialEq)]
#[serde(rename_all = "camelCase", default)]
pub struct ProviderSettings {
    pub model: String,
    pub api_key: String,
    pub base_url: String,
    pub cli_path: String,
}

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
#[serde(rename_all = "camelCase", default)]
pub struct Settings {
    pub provider: String,
    pub max_tokens: u32,
    /// Interface language: `"system"` (default), `"pt-BR"` or `"en"`.
    pub language: String,
    /// Download updates automatically (AppImage only). Default: true.
    pub auto_update: bool,
    /// Let the AI search the web (DuckDuckGo and YouTube, no key) to find real links. Default: true.
    pub web_search: bool,
    pub providers: BTreeMap<String, ProviderSettings>,
}

impl Default for Settings {
    fn default() -> Self {
        Settings {
            provider: catalog::DEFAULT_PROVIDER.into(),
            max_tokens: DEFAULT_MAX_TOKENS,
            language: LANG_SYSTEM.into(),
            auto_update: true,
            web_search: true,
            providers: BTreeMap::new(),
        }
    }
}

impl Settings {
    /// Saved settings of a provider (empty if it was never configured).
    pub fn of(&self, id: &str) -> ProviderSettings {
        self.providers.get(id).cloned().unwrap_or_default()
    }

    /// Final adjustments: unknown provider becomes `claude-cli`, the token limit is never 0,
    /// unknown language becomes `"system"`.
    fn normalized(mut self) -> Settings {
        self.provider = catalog::normalize_id(&self.provider).into();
        if self.max_tokens == 0 {
            self.max_tokens = DEFAULT_MAX_TOKENS;
        }
        if ![LANG_SYSTEM, LANG_PT_BR, LANG_EN].contains(&self.language.as_str()) {
            self.language = LANG_SYSTEM.into();
        }
        self
    }
}

/// Claude Code aliases become API model names (`sonnet` → `claude-sonnet-5-5`).
pub fn anthropic_model(model: &str) -> String {
    match model {
        "sonnet" => "claude-sonnet-5-5".into(),
        "opus" => "claude-opus-5-5".into(),
        "haiku" => "claude-haiku-5-5".into(),
        other => other.into(),
    }
}

/// Converts the `settings.json` content (new or old format) into `Settings`.
pub fn parse(raw: &Value) -> Settings {
    let legacy = raw.get("backend").is_some() && raw.get("providers").is_none();
    let s = if legacy {
        migrate_legacy(raw)
    } else {
        serde_json::from_value::<Settings>(raw.clone()).unwrap_or_default()
    };
    s.normalized()
}

/// Old format `{backend, model, apiKey, cliPath, maxTokens}` → new format.
fn migrate_legacy(raw: &Value) -> Settings {
    let text = |k: &str| raw.get(k).and_then(|v| v.as_str()).unwrap_or("").trim().to_string();
    let (backend, model, api_key, cli_path) = (text("backend"), text("model"), text("apiKey"), text("cliPath"));
    let mut s = Settings::default();
    if let Some(n) = raw.get("maxTokens").and_then(|v| v.as_u64()) {
        s.max_tokens = n.min(u32::MAX as u64) as u32;
    }
    // the old key always goes to Anthropic and the old cliPath always to the CLI, whatever the backend was
    let mut cli = ProviderSettings { cli_path, ..Default::default() };
    let mut api = ProviderSettings { api_key, ..Default::default() };
    if backend == "api" {
        s.provider = "anthropic".into();
        if !model.is_empty() {
            api.model = anthropic_model(&model);
        }
    } else {
        s.provider = "claude-cli".into();
        cli.model = model;
    }
    for (id, p) in [("claude-cli", cli), ("anthropic", api)] {
        if p != ProviderSettings::default() {
            s.providers.insert(id.into(), p);
        }
    }
    s
}

/// Merges what the frontend sent with what is saved. Pure function (no `AppHandle`).
/// - `apiKey` containing `…` (the mask) keeps the saved key of that provider; empty deletes it.
/// - unknown active provider → `claude-cli`.
/// - `language` unknown or missing → `"system"`; `effectiveLanguage` is ignored.
pub fn merge_for_save(current: &Settings, incoming: &Value, lang: Lang) -> Result<Settings, String> {
    let mut new: Settings = serde_json::from_value(incoming.clone())
        .map_err(|e| tr!(lang, "Invalid settings: {e}", "Configurações inválidas: {e}"))?;
    for (id, p) in new.providers.iter_mut() {
        if p.api_key.contains('…') {
            p.api_key = current.providers.get(id).map(|c| c.api_key.clone()).unwrap_or_default();
        } else {
            p.api_key = p.api_key.trim().to_string();
        }
        p.model = p.model.trim().to_string();
        p.base_url = p.base_url.trim().to_string();
        p.cli_path = p.cli_path.trim().to_string();
    }
    Ok(new.normalized())
}

/// View returned by `get_settings`: masked keys, `apiKeySet` per provider, plus `language`
/// (the saved value) and `effectiveLanguage` (`"pt-BR"` or `"en"`).
pub fn masked_view(s: &Settings) -> Value {
    masked_view_for(s, Lang::from_settings(s))
}

fn masked_view_for(s: &Settings, effective: Lang) -> Value {
    let mut providers = Map::new();
    for (id, p) in &s.providers {
        providers.insert(
            id.clone(),
            json!({
                "model": p.model,
                "apiKey": mask_key(&p.api_key),
                "apiKeySet": !p.api_key.is_empty(),
                "baseUrl": p.base_url,
                "cliPath": p.cli_path,
            }),
        );
    }
    json!({
        "provider": s.provider,
        "maxTokens": s.max_tokens,
        "language": s.language,
        "effectiveLanguage": effective.code(),
        "autoUpdate": s.auto_update,
        "webSearch": s.web_search,
        "providers": providers,
    })
}

pub fn load(app: &AppHandle) -> Settings {
    // the error text is discarded here, so the language does not matter
    let Ok(dir) = data_dir(app, Lang::En) else { return Settings::default() };
    fs::read_to_string(dir.join("settings.json"))
        .ok()
        .and_then(|s| serde_json::from_str::<Value>(&s).ok())
        .map(|v| parse(&v))
        .unwrap_or_default()
}

fn store(app: &AppHandle, s: &Settings, lang: Lang) -> Result<(), String> {
    let path = data_dir(app, lang)?.join("settings.json");
    let tmp = path.with_extension("json.tmp");
    let data = serde_json::to_vec_pretty(s).map_err(|e| {
        tr!(lang, "Could not serialize the settings: {e}", "Não consegui serializar as configurações: {e}")
    })?;
    fs::write(&tmp, data)
        .map_err(|e| tr!(lang, "Could not write the settings: {e}", "Não consegui gravar as configurações: {e}"))?;
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        fs::set_permissions(&tmp, fs::Permissions::from_mode(0o600)).map_err(|e| {
            tr!(
                lang,
                "Could not protect the settings file: {e}",
                "Não consegui proteger o arquivo de configurações: {e}"
            )
        })?;
    }
    fs::rename(&tmp, &path).map_err(|e| {
        tr!(
            lang,
            "Could not finish saving the settings: {e}",
            "Não consegui concluir a gravação das configurações: {e}"
        )
    })
}

pub fn mask_key(key: &str) -> String {
    if key.is_empty() {
        return String::new();
    }
    let chars: Vec<char> = key.chars().collect();
    if chars.len() <= 12 {
        return "…".into();
    }
    let head: String = chars[..7].iter().collect();
    let tail: String = chars[chars.len() - 4..].iter().collect();
    format!("{head}…{tail}")
}

#[tauri::command]
pub async fn get_settings(app: AppHandle) -> Result<Value, String> {
    Ok(masked_view(&load(&app)))
}

#[tauri::command]
pub async fn save_settings(app: AppHandle, settings: Value) -> Result<(), String> {
    let current = load(&app);
    let lang = Lang::from_settings(&current);
    let merged = merge_for_save(&current, &settings, lang)?;
    store(&app, &merged, lang)
}

#[cfg(test)]
mod tests {
    use super::*;

    const EN: Lang = Lang::En;

    #[test]
    fn mask() {
        assert_eq!(mask_key("sk-ant-api03-abcdefghijklmnop1234"), "sk-ant-…1234");
        assert_eq!(mask_key(""), "");
        assert_eq!(mask_key("short"), "…");
    }

    #[test]
    fn migrates_legacy_cli_backend() {
        let old = json!({"backend":"cli","model":"opus","apiKey":"sk-ant-old","cliPath":"/x/claude","maxTokens":8000});
        let s = parse(&old);
        assert_eq!(s.provider, "claude-cli");
        assert_eq!(s.max_tokens, 8000);
        assert_eq!(s.language, "system");
        assert_eq!(s.of("claude-cli").model, "opus");
        assert_eq!(s.of("claude-cli").cli_path, "/x/claude");
        // the old key goes to Anthropic even with the cli backend
        assert_eq!(s.of("anthropic").api_key, "sk-ant-old");
        assert_eq!(s.of("anthropic").model, "");
    }

    #[test]
    fn migrates_legacy_api_backend() {
        let old = json!({"backend":"api","model":"sonnet","apiKey":"sk-ant-old","cliPath":"/x/claude","maxTokens":16000});
        let s = parse(&old);
        assert_eq!(s.provider, "anthropic");
        assert_eq!(s.of("anthropic").api_key, "sk-ant-old");
        assert_eq!(s.of("anthropic").model, "claude-sonnet-5-5");
        assert_eq!(s.of("claude-cli").cli_path, "/x/claude");
    }

    #[test]
    fn migrates_legacy_api_backend_with_full_model_and_with_none() {
        let s = parse(&json!({"backend":"api","model":"claude-opus-5-5","apiKey":"k"}));
        assert_eq!(s.of("anthropic").model, "claude-opus-5-5");
        let s = parse(&json!({"backend":"api"}));
        assert_eq!(s.provider, "anthropic");
        assert_eq!(s.max_tokens, 16000);
    }

    #[test]
    fn new_format_passes_through() {
        let raw = json!({"provider":"gemini","maxTokens":4000,"providers":{"gemini":{"model":"g-1","apiKey":"AIza123"}}});
        let s = parse(&raw);
        assert_eq!(s.provider, "gemini");
        assert_eq!(s.max_tokens, 4000);
        assert_eq!(s.language, "system"); // missing = system
        assert_eq!(s.of("gemini").api_key, "AIza123");
        assert_eq!(s.of("ollama"), ProviderSettings::default());
    }

    #[test]
    fn empty_or_strange_file_uses_defaults() {
        assert_eq!(parse(&json!({})), Settings::default());
        assert_eq!(parse(&json!("junk")), Settings::default());
    }

    #[test]
    fn save_with_masked_key_keeps_the_old_key_of_that_provider() {
        let mut cur = Settings::default();
        cur.providers.insert("gemini".into(), ProviderSettings { api_key: "AIza-secret-1234567".into(), ..Default::default() });
        cur.providers.insert("openai".into(), ProviderSettings { api_key: "sk-openai-9999999999".into(), ..Default::default() });
        let incoming = json!({
            "provider": "gemini", "maxTokens": 16000,
            "providers": {
                "gemini": {"model":"g-1", "apiKey": mask_key("AIza-secret-1234567"), "apiKeySet": true},
                "openai": {"model":"gpt", "apiKey": ""},
                "groq":   {"apiKey": "  gsk_new  "},
                "mistral": {"apiKey": "ab…cd"}
            }
        });
        let s = merge_for_save(&cur, &incoming, EN).unwrap();
        assert_eq!(s.of("gemini").api_key, "AIza-secret-1234567");
        assert_eq!(s.of("gemini").model, "g-1");
        assert_eq!(s.of("openai").api_key, ""); // "" deletes
        assert_eq!(s.of("groq").api_key, "gsk_new"); // new key, trimmed
        assert_eq!(s.of("mistral").api_key, ""); // mask without a saved key does not become junk
    }

    #[test]
    fn save_does_not_mix_keys_between_providers() {
        let mut cur = Settings::default();
        cur.providers.insert("openai".into(), ProviderSettings { api_key: "sk-openai-9999999999".into(), ..Default::default() });
        let s = merge_for_save(&cur, &json!({"providers":{"gemini":{"apiKey":"AI…ab"}}}), EN).unwrap();
        assert_eq!(s.of("gemini").api_key, "");
    }

    #[test]
    fn save_unknown_provider_becomes_cli_and_zero_tokens_become_default() {
        let s = merge_for_save(&Settings::default(), &json!({"provider":"does-not-exist","maxTokens":0,"providers":{}}), EN).unwrap();
        assert_eq!(s.provider, "claude-cli");
        assert_eq!(s.max_tokens, 16000);
        assert!(merge_for_save(&Settings::default(), &json!({"providers":"x"}), EN).is_err());
    }

    #[test]
    fn invalid_settings_error_is_bilingual() {
        let bad = json!({"providers":"x"});
        let en = merge_for_save(&Settings::default(), &bad, Lang::En).unwrap_err();
        let pt = merge_for_save(&Settings::default(), &bad, Lang::PtBr).unwrap_err();
        assert!(en.starts_with("Invalid settings: "), "{en}");
        assert!(pt.starts_with("Configurações inválidas: "), "{pt}");
    }

    #[test]
    fn language_round_trip() {
        for lang in ["system", "pt-BR", "en"] {
            let s = merge_for_save(&Settings::default(), &json!({"language": lang}), EN).unwrap();
            assert_eq!(s.language, lang);
            // serialize like `store` does and read it back like `load` does
            let on_disk: Value = serde_json::from_slice(&serde_json::to_vec_pretty(&s).unwrap()).unwrap();
            assert_eq!(on_disk["language"], lang);
            assert_eq!(parse(&on_disk).language, lang);
        }
    }

    #[test]
    fn web_search_defaults_to_true_and_round_trips() {
        assert!(parse(&json!({"provider": "claude-cli"})).web_search, "old settings files get the search");
        let off = merge_for_save(&Settings::default(), &json!({"webSearch": false}), EN).unwrap();
        assert!(!off.web_search);
        let on_disk = serde_json::to_value(&off).unwrap();
        assert_eq!(on_disk["webSearch"], false);
        assert!(!parse(&on_disk).web_search);
        assert_eq!(masked_view(&off)["webSearch"], false);
        assert_eq!(masked_view(&Settings::default())["webSearch"], true);
    }

    #[test]
    fn auto_update_defaults_to_true_and_round_trips() {
        assert!(parse(&json!({"provider": "claude-cli"})).auto_update, "old settings files get updates");
        assert!(merge_for_save(&Settings::default(), &json!({}), EN).unwrap().auto_update);
        let off = merge_for_save(&Settings::default(), &json!({"autoUpdate": false}), EN).unwrap();
        let on_disk: Value = serde_json::from_slice(&serde_json::to_vec_pretty(&off).unwrap()).unwrap();
        assert_eq!(on_disk["autoUpdate"], false);
        assert!(!parse(&on_disk).auto_update);
        assert_eq!(masked_view(&off)["autoUpdate"], false);
    }

    #[test]
    fn unknown_or_missing_language_becomes_system_on_save() {
        let s = merge_for_save(&Settings::default(), &json!({"language": "klingon"}), EN).unwrap();
        assert_eq!(s.language, "system");
        let s = merge_for_save(&Settings::default(), &json!({}), EN).unwrap();
        assert_eq!(s.language, "system");
        // loading a file with a bad value normalizes it too
        assert_eq!(parse(&json!({"language": "fr"})).language, "system");
    }

    #[test]
    fn effective_language_coming_back_is_ignored() {
        let incoming = json!({"language": "en", "effectiveLanguage": "pt-BR"});
        let s = merge_for_save(&Settings::default(), &incoming, EN).unwrap();
        assert_eq!(s.language, "en");
        let on_disk = serde_json::to_value(&s).unwrap();
        assert!(on_disk.get("effectiveLanguage").is_none());
    }

    #[test]
    fn masked_view_has_language_and_effective_language() {
        let mut s = Settings::default();
        let v = masked_view_for(&s, Lang::PtBr);
        assert_eq!((v["language"].as_str(), v["effectiveLanguage"].as_str()), (Some("system"), Some("pt-BR")));
        s.language = "en".into();
        let v = masked_view(&s); // explicit language: does not depend on the environment
        assert_eq!((v["language"].as_str(), v["effectiveLanguage"].as_str()), (Some("en"), Some("en")));
        s.language = "pt-BR".into();
        assert_eq!(masked_view(&s)["effectiveLanguage"], "pt-BR");
    }

    #[test]
    fn masked_view_does_not_leak_the_key() {
        let mut s = Settings::default();
        s.providers.insert("anthropic".into(), ProviderSettings { api_key: "sk-ant-api03-abcdefghijklmnop1234".into(), ..Default::default() });
        s.providers.insert("ollama".into(), ProviderSettings { base_url: "http://localhost:11434/v1".into(), ..Default::default() });
        let v = masked_view(&s);
        assert_eq!(v["providers"]["anthropic"]["apiKey"], "sk-ant-…1234");
        assert_eq!(v["providers"]["anthropic"]["apiKeySet"], true);
        assert_eq!(v["providers"]["ollama"]["apiKeySet"], false);
        assert!(!v.to_string().contains("abcdefghijklmnop"));
    }
}
