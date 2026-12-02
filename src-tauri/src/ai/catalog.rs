//! Catalog of AI providers (presets). The order here is the order shown in the app.
//! `label` and `description` exist in English and Portuguese; `to_json(lang)` picks one.

use serde::Serialize;
use serde_json::Value;

use crate::i18n::{Lang, Text};

pub const KIND_CLAUDE_CLI: &str = "claude-cli";
pub const KIND_ANTHROPIC: &str = "anthropic";
pub const KIND_OPENAI: &str = "openai";

pub const DEFAULT_PROVIDER: &str = "claude-cli";

#[derive(Serialize, Clone, Debug)]
#[serde(rename_all = "camelCase")]
pub struct Preset {
    pub id: &'static str,
    #[serde(skip)]
    pub label: Text,
    pub kind: &'static str,
    #[serde(skip)]
    pub description: Text,
    pub needs_key: bool,
    pub key_hint: &'static str,
    pub key_url: &'static str,
    pub default_base_url: &'static str,
    pub editable_base_url: bool,
    pub local: bool,
    pub models: &'static [&'static str],
    pub default_model: &'static str,
}

impl Preset {
    /// Provider name in the given language.
    pub fn label(&self, lang: Lang) -> &'static str {
        self.label.get(lang)
    }

    /// The JSON sent by `ai_providers`, with `label` and `description` in the given language.
    pub fn to_json(&self, lang: Lang) -> Value {
        let mut v = serde_json::to_value(self).unwrap_or(Value::Null);
        v["label"] = Value::from(self.label.get(lang));
        v["description"] = Value::from(self.description.get(lang));
        v
    }
}

const NO_MODELS: &[&str] = &[];

/// Preset of an OpenAI-compatible server; the fields that vary come as parameters.
const fn openai(id: &'static str, label: Text, description: Text, base_url: &'static str) -> Preset {
    Preset {
        id,
        label,
        kind: KIND_OPENAI,
        description,
        needs_key: true,
        key_hint: "",
        key_url: "",
        default_base_url: base_url,
        editable_base_url: false,
        local: false,
        models: NO_MODELS,
        default_model: "",
    }
}

static CATALOG: [Preset; 11] = [
    Preset {
        id: "claude-cli",
        label: Text::new("Claude Code CLI", "Claude Code CLI"),
        kind: KIND_CLAUDE_CLI,
        description: Text::new(
            "Uses your Claude Pro/Max subscription through the installed Claude Code. No extra API cost.",
            "Usa a sua assinatura Claude Pro/Max pelo Claude Code instalado. Sem custo extra de API.",
        ),
        needs_key: false,
        key_hint: "",
        key_url: "",
        default_base_url: "",
        editable_base_url: false,
        local: true,
        models: &["sonnet", "opus", "haiku"],
        default_model: "sonnet",
    },
    Preset {
        id: "anthropic",
        label: Text::new("Anthropic API", "API da Anthropic"),
        kind: KIND_ANTHROPIC,
        description: Text::new(
            "Anthropic API key, billed separately from the subscription.",
            "Chave da API da Anthropic, cobrada à parte da assinatura.",
        ),
        needs_key: true,
        key_hint: "sk-ant-…",
        key_url: "https://console.anthropic.com/settings/keys",
        default_base_url: "https://api.anthropic.com",
        editable_base_url: false,
        local: false,
        models: &["claude-sonnet-5-5", "claude-opus-5-5", "claude-haiku-5-5"],
        default_model: "claude-sonnet-5-5",
    },
    Preset {
        key_hint: "sk-…",
        key_url: "https://platform.openai.com/api-keys",
        ..openai(
            "openai",
            Text::new("OpenAI", "OpenAI"),
            Text::new("OpenAI API key, billed by usage.", "Chave da API da OpenAI, cobrada por uso."),
            "https://api.openai.com/v1",
        )
    },
    Preset {
        key_hint: "AIza…",
        key_url: "https://aistudio.google.com/apikey",
        ..openai(
            "gemini",
            Text::new("Google Gemini", "Google Gemini"),
            Text::new(
                "Google AI Studio key. Has a free quota.",
                "Chave do Google AI Studio. Tem cota gratuita.",
            ),
            "https://generativelanguage.googleapis.com/v1beta/openai",
        )
    },
    Preset {
        key_hint: "sk-or-…",
        key_url: "https://openrouter.ai/keys",
        ..openai(
            "openrouter",
            Text::new("OpenRouter", "OpenRouter"),
            Text::new(
                "One key for hundreds of models from many labs.",
                "Uma só chave para centenas de modelos de vários laboratórios.",
            ),
            "https://openrouter.ai/api/v1",
        )
    },
    Preset {
        key_hint: "sk-…",
        key_url: "https://platform.deepseek.com/api_keys",
        ..openai(
            "deepseek",
            Text::new("DeepSeek", "DeepSeek"),
            Text::new("DeepSeek API key, very cheap.", "Chave da API da DeepSeek, bem barata."),
            "https://api.deepseek.com/v1",
        )
    },
    Preset {
        key_hint: "gsk_…",
        key_url: "https://console.groq.com/keys",
        ..openai(
            "groq",
            Text::new("Groq", "Groq"),
            Text::new(
                "Groq key, very fast answers and a free quota.",
                "Chave da Groq, respostas muito rápidas e cota gratuita.",
            ),
            "https://api.groq.com/openai/v1",
        )
    },
    Preset {
        key_url: "https://console.mistral.ai/api-keys",
        ..openai(
            "mistral",
            Text::new("Mistral", "Mistral"),
            Text::new("Mistral API key.", "Chave da API da Mistral."),
            "https://api.mistral.ai/v1",
        )
    },
    Preset {
        needs_key: false,
        editable_base_url: true,
        local: true,
        ..openai(
            "ollama",
            Text::new("Ollama (local)", "Ollama (local)"),
            Text::new(
                "Models running on your computer with Ollama. No key and no internet.",
                "Modelos rodando no seu computador com o Ollama. Sem chave e sem internet.",
            ),
            "http://localhost:11434/v1",
        )
    },
    Preset {
        needs_key: false,
        editable_base_url: true,
        local: true,
        ..openai(
            "lmstudio",
            Text::new("LM Studio (local)", "LM Studio (local)"),
            Text::new(
                "Models running on your computer with the LM Studio local server.",
                "Modelos rodando no seu computador com o servidor local do LM Studio.",
            ),
            "http://localhost:1234/v1",
        )
    },
    Preset {
        needs_key: false,
        editable_base_url: true,
        ..openai(
            "custom",
            Text::new("Other OpenAI-compatible", "Outro compatível com OpenAI"),
            Text::new(
                "Any server with an API in the OpenAI format. The key is optional.",
                "Qualquer servidor com a API no formato da OpenAI. A chave é opcional.",
            ),
            "",
        )
    },
];

pub fn all() -> &'static [Preset] {
    &CATALOG
}

pub fn find(id: &str) -> Option<&'static Preset> {
    CATALOG.iter().find(|p| p.id == id)
}

/// Unknown id falls back to the Claude Code CLI.
pub fn normalize_id(id: &str) -> &'static str {
    find(id.trim()).map(|p| p.id).unwrap_or(DEFAULT_PROVIDER)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashSet;

    #[test]
    fn unique_ids_in_spec_order() {
        let ids: Vec<&str> = all().iter().map(|p| p.id).collect();
        assert_eq!(
            ids,
            ["claude-cli", "anthropic", "openai", "gemini", "openrouter", "deepseek", "groq", "mistral", "ollama", "lmstudio", "custom"]
        );
        assert_eq!(ids.iter().collect::<HashSet<_>>().len(), ids.len());
        assert_eq!(all()[0].id, "claude-cli");
    }

    #[test]
    fn valid_kinds() {
        for p in all() {
            assert!([KIND_CLAUDE_CLI, KIND_ANTHROPIC, KIND_OPENAI].contains(&p.kind), "{}", p.id);
        }
    }

    #[test]
    fn spec_fields() {
        let custom = find("custom").unwrap();
        assert!(!custom.needs_key && custom.editable_base_url && !custom.local && custom.default_base_url.is_empty());
        let ollama = find("ollama").unwrap();
        assert!(!ollama.needs_key && ollama.local && ollama.editable_base_url);
        assert_eq!(find("gemini").unwrap().models.len(), 0);
        assert_eq!(find("claude-cli").unwrap().default_model, "sonnet");
        assert_eq!(find("anthropic").unwrap().models.len(), 3);
        assert!(find("openai").unwrap().needs_key);
        assert!(!find("openai").unwrap().editable_base_url);
    }

    #[test]
    fn json_is_camel_case() {
        let v = find("gemini").unwrap().to_json(Lang::En);
        assert_eq!(v["needsKey"], true);
        assert_eq!(v["defaultBaseUrl"], "https://generativelanguage.googleapis.com/v1beta/openai");
        assert_eq!(v["editableBaseUrl"], false);
        assert_eq!(v["models"], serde_json::json!([]));
    }

    #[test]
    fn json_texts_follow_the_language() {
        let en = find("anthropic").unwrap().to_json(Lang::En);
        assert_eq!(en["label"], "Anthropic API");
        assert_eq!(en["description"], "Anthropic API key, billed separately from the subscription.");
        let pt = find("anthropic").unwrap().to_json(Lang::PtBr);
        assert_eq!(pt["label"], "API da Anthropic");
        assert_eq!(pt["description"], "Chave da API da Anthropic, cobrada à parte da assinatura.");
        // the JSON field names do not change with the language
        assert_eq!(en["kind"], pt["kind"]);
        assert_eq!(find("custom").unwrap().label(Lang::En), "Other OpenAI-compatible");
    }

    #[test]
    fn every_text_exists_in_both_languages() {
        for p in all() {
            assert!(!p.label.en.is_empty() && !p.label.pt.is_empty(), "{}", p.id);
            assert!(!p.description.en.is_empty() && !p.description.pt.is_empty(), "{}", p.id);
            assert_ne!(p.description.en, p.description.pt, "{}", p.id);
        }
    }

    #[test]
    fn unknown_id_becomes_cli() {
        assert_eq!(normalize_id("gemini"), "gemini");
        assert_eq!(normalize_id("xyz"), "claude-cli");
        assert_eq!(normalize_id(""), "claude-cli");
    }
}
