// Settings dialog and the connection indicator in the top bar.
import { invoke, ask } from "./api.js";
import { state } from "./store.js";
import { h, btn, openDialog, toast } from "./util.js";
import { THEMES, getTheme, setTheme } from "./theme.js";
import { LANGUAGES, t } from "./i18n.js";
import { appInfo, checkAndInstall } from "./updates.js";

// Claude Code CLI model aliases and how they are shown
const CLI_MODELS = { sonnet: "Sonnet", opus: "Opus", haiku: "Haiku" };
const modelName = (kind, m) => (kind === "claude-cli" ? CLI_MODELS[m] || m : m);

// "Test connection" sends a tiny request to the active provider.
const TEST_SYSTEM = "You are a concise assistant.";
const TEST_MESSAGE = "Reply only: ok";

export async function refreshConnection() {
  const conn = document.getElementById("conn");
  const text = document.getElementById("conn-text");
  try {
    const c = await invoke("ai_status");
    state.ai = c;
    const model = modelName(c.kind, c.model);
    text.textContent = model ? `${c.label} · ${model}` : `${c.label} · ${t("conn.chooseModel")}`;
    conn.className = `conn ${c.ready ? "ok" : "bad"}`;
    conn.title = c.detail || "";
  } catch (e) {
    text.textContent = t("conn.offline");
    conn.className = "conn bad";
    conn.title = String(e);
  }
}

const GROUPS = [
  ["settings.group.subscription", (p) => p.kind === "claude-cli"],
  ["settings.group.cloud", (p) => p.kind !== "claude-cli" && !p.local],
  ["settings.group.local", (p) => p.kind !== "claude-cli" && p.local],
];

export async function openSettings() {
  let s, providers;
  try {
    [providers, s] = await Promise.all([invoke("ai_providers"), invoke("get_settings")]);
  } catch (e) { toast(t("settings.readError", { error: e }), { error: true }); return; }

  const byId = Object.fromEntries(providers.map((p) => [p.id, p]));
  let current = byId[s.provider] ? s.provider : providers[0]?.id;
  let languageDraft = s.language || "system";
  let autoUpdateDraft = s.autoUpdate !== false;
  let webSearchDraft = s.webSearch !== false;
  const info = await appInfo();
  let drafts = {};
  const seed = () => {
    drafts = {};
    for (const p of providers) drafts[p.id] = { model: "", apiKey: "", baseUrl: "", cliPath: "", ...(s.providers?.[p.id] || {}) };
  };
  seed();

  const select = h("select", { id: "set-provider", class: "big-select", "aria-label": t("settings.provider.label") },
    GROUPS.map(([key, test]) => {
      const list = providers.filter(test);
      return list.length ? h("optgroup", { label: t(key) }, list.map((p) => h("option", { value: p.id, text: p.label }))) : null;
    }));
  select.value = current;
  const desc = h("p", { class: "hint" });
  const fields = h("div", { class: "prov-fields" });
  const result = h("p", { class: "test-result", role: "status" });

  // Fields of the current provider; values come from the draft and go back to it in capture().
  let inputs = {};
  const capture = () => {
    const d = drafts[current];
    if (!d) return;
    if (inputs.model) d.model = inputs.model.value.trim();
    if (inputs.apiKey) d.apiKey = inputs.apiKey.value;
    if (inputs.baseUrl) d.baseUrl = inputs.baseUrl.value.trim();
    if (inputs.cliPath) d.cliPath = inputs.cliPath.value.trim();
  };

  const render = () => {
    const p = byId[current];
    const d = drafts[current];
    inputs = {};
    desc.textContent = p.description || "";
    const kids = [];
    const fixed = Array.isArray(p.models) && p.models.length > 0;

    // model
    if (fixed) {
      const opts = [...p.models];
      const value = d.model || p.defaultModel || opts[0];
      if (!opts.includes(value)) opts.push(value);
      const sel = h("select", { id: "set-model" }, opts.map((m) => h("option", { value: m, text: modelName(p.kind, m) })));
      sel.value = value;
      inputs.model = sel;
      kids.push(h("div", { class: "field" }, h("label", { for: "set-model", text: t("settings.model.label") }), sel));
    } else {
      const list = h("datalist", { id: "set-model-list" });
      const input = h("input", { type: "text", id: "set-model", list: "set-model-list", autocomplete: "off", spellcheck: "false", placeholder: t("settings.model.placeholder") });
      input.value = d.model || "";
      inputs.model = input;
      const load = btn(t("settings.model.load"), { cls: "load-models", onClick: async () => {
        load.disabled = true;
        result.className = "test-result";
        result.textContent = t("settings.model.loading");
        try {
          await persist();
          const ids = await invoke("ai_list_models", { provider: current });
          // persist() redrew the fields, so the visible datalist is the new one
          document.getElementById("set-model-list")?.replaceChildren(...ids.map((m) => h("option", { value: m })));
          result.className = "test-result ok";
          result.textContent = ids.length ? t("settings.model.loaded", { count: ids.length }) : t("settings.model.none");
        } catch (e) {
          result.className = "test-result bad";
          result.textContent = String(e?.message || e);
        } finally { load.disabled = false; }
      } });
      kids.push(h("div", { class: "field" }, h("label", { for: "set-model", text: t("settings.model.label") }),
        h("div", { class: "model-row" }, input, load), list,
        h("p", { class: "hint", text: t("settings.model.hint") })));
    }

    // API key (cloud providers; optional when needsKey is false)
    if (p.kind !== "claude-cli" && !p.local) {
      const key = h("input", { type: "password", id: "set-key", autocomplete: "off", spellcheck: "false", placeholder: p.keyHint || "" });
      key.value = d.apiKey || "";
      inputs.apiKey = key;
      const hints = [h("p", { class: "hint", text: t(p.needsKey ? "settings.key.stored" : "settings.key.storedOptional") })];
      if (p.keyUrl) hints.push(h("p", { class: "hint" }, t("settings.key.create"), h("span", { class: "url", text: p.keyUrl })));
      kids.push(h("div", { class: "field" }, h("label", { for: "set-key", text: t(p.needsKey ? "settings.key.label" : "settings.key.labelOptional") }), key, hints));
    }

    // address
    if (p.editableBaseUrl) {
      const url = h("input", { type: "text", id: "set-url", autocomplete: "off", spellcheck: "false", placeholder: p.defaultBaseUrl || "https://…" });
      url.value = d.baseUrl || "";
      inputs.baseUrl = url;
      kids.push(h("div", { class: "field" }, h("label", { for: "set-url", text: t("settings.url.label") }), url,
        h("p", { class: "hint", text: t(p.defaultBaseUrl ? "settings.url.hintDefault" : "settings.url.hintRequired") })));
    }

    // CLI path
    if (p.kind === "claude-cli") {
      const cli = h("input", { type: "text", id: "set-cli", spellcheck: "false", placeholder: t("settings.cli.placeholder") });
      cli.value = d.cliPath || "";
      inputs.cliPath = cli;
      kids.push(h("div", { class: "field" }, h("label", { for: "set-cli", text: t("settings.cli.label") }), cli,
        h("p", { class: "hint", text: t("settings.cli.hintAuto") }),
        h("p", { class: "hint", text: t("settings.cli.hintLogin") })));
    }
    fields.replaceChildren(...kids);
  };

  select.addEventListener("change", () => {
    capture();
    current = select.value;
    result.className = "test-result";
    result.textContent = "";
    render();
  });
  render();

  // Theme: applies right away (it doesn't wait for "Save"). Same look as the other choices.
  const themeRow = h("div", { class: "choice-row" },
    THEMES.map((id) => {
      const input = h("input", { type: "radio", name: "theme", value: id });
      input.checked = getTheme() === id;
      input.addEventListener("change", () => input.checked && setTheme(id));
      return h("label", { class: "choice compact" }, input, h("strong", { text: t(`theme.${id}`) }));
    }));

  // Language: only a draft until "Save"; a new language reloads the page after saving.
  const languageRow = h("div", { class: "choice-row" },
    [{ id: "system", label: t("settings.language.system") }, ...LANGUAGES].map(({ id, label }) => {
      const input = h("input", { type: "radio", name: "language", value: id });
      input.checked = languageDraft === id;
      input.addEventListener("change", () => { if (input.checked) languageDraft = id; });
      return h("label", { class: "choice compact" }, input, h("strong", { text: label }));
    }));

  // Whole Settings object in the format saved by Rust; masked keys stay untouched if they weren't edited.
  const collect = ({ withLanguage = false } = {}) => {
    capture();
    const { effectiveLanguage, ...rest } = s;
    const out = { ...rest, provider: current, providers: {}, language: withLanguage ? languageDraft : (s.language || "system"), autoUpdate: autoUpdateDraft, webSearch: webSearchDraft };
    for (const id of Object.keys({ ...(s.providers || {}), ...drafts })) {
      const { apiKeySet, ...fieldsOf } = { ...(s.providers?.[id] || {}), ...(drafts[id] || {}) };
      out.providers[id] = fieldsOf;
    }
    return out;
  };
  const persist = async (opts) => {
    await invoke("save_settings", { settings: collect(opts) });
    s = await invoke("get_settings");
    state.settings = s;
    seed();
    render();
    refreshConnection();
  };

  const testBtn = btn(t("settings.test.button"), { onClick: async () => {
    testBtn.disabled = true;
    result.className = "test-result";
    result.textContent = t("settings.test.running");
    try {
      await persist();
      const t0 = performance.now();
      const reply = await ask({ system: TEST_SYSTEM, messages: [{ role: "user", content: TEST_MESSAGE }] });
      result.className = "test-result ok";
      result.textContent = t("settings.test.ok", { seconds: ((performance.now() - t0) / 1000).toFixed(1), reply: reply.trim().slice(0, 40) });
    } catch (e) {
      result.className = "test-result bad";
      result.textContent = e.message;
    } finally { testBtn.disabled = false; }
  } });

  // Updates: only the AppImage can update itself; the other builds just show their version.
  const autoBox = h("input", { type: "checkbox", id: "set-auto-update" });
  autoBox.checked = autoUpdateDraft;
  autoBox.disabled = !info.updatable;
  autoBox.addEventListener("change", () => { autoUpdateDraft = autoBox.checked; });
  const checkBtn = btn(t("updates.check"), { onClick: async () => {
    checkBtn.disabled = true;
    try { await checkAndInstall(); } finally { checkBtn.disabled = false; }
  } });
  checkBtn.disabled = !info.updatable;
  const updatesField = h("fieldset", { class: "field" }, h("legend", { text: t("updates.label") }),
    h("p", { class: "hint", text: t("updates.version", { version: info.version }) }),
    h("label", { class: "check-row" }, autoBox, h("span", { text: t("updates.auto") })),
    h("div", { class: "row" }, checkBtn),
    h("p", { class: "hint", text: info.updatable ? t("updates.hint") : t("updates.notAppImage") }));

  // Web search: the AI's web_search tool (and Claude Code's own search).
  const searchBox = h("input", { type: "checkbox", id: "set-web-search" });
  searchBox.checked = webSearchDraft;
  searchBox.addEventListener("change", () => { webSearchDraft = searchBox.checked; });
  const searchField = h("fieldset", { class: "field" }, h("legend", { text: t("webSearch.label") }),
    h("label", { class: "check-row" }, searchBox, h("span", { text: t("webSearch.toggle") })),
    h("p", { class: "hint", text: t("webSearch.hint") }));

  // Skills: the user's editable copy of the prompts (kept across updates).
  const skillsBtn = btn(t("skills.open"), { onClick: async () => {
    try { await invoke("skills_open_folder"); } catch (e) { toast(String(e), { error: true }); }
  } });
  const skillsField = h("fieldset", { class: "field" }, h("legend", { text: t("skills.label") }),
    h("div", { class: "row" }, skillsBtn),
    h("p", { class: "hint", text: t("skills.hint") }));

  openDialog({
    title: t("settings.title"),
    cls: "settings",
    body: [
      h("fieldset", { class: "field" }, h("legend", { text: t("settings.theme.label") }), themeRow,
        h("p", { class: "hint", text: t("settings.theme.hint") })),
      h("fieldset", { class: "field" }, h("legend", { text: t("settings.language.label") }), languageRow,
        h("p", { class: "hint", text: t("settings.language.hint") })),
      h("div", { class: "field" }, h("label", { for: "set-provider", text: t("settings.provider.label") }), select, desc),
      fields,
      h("div", { class: "test-row" }, testBtn, result),
      searchField,
      skillsField,
      updatesField,
    ],
    actions: [
      { label: t("common.cancel"), kind: "ghost" },
      { label: t("common.save"), kind: "primary", onClick: async () => {
        try {
          await persist({ withLanguage: true });
          if (languageDraft !== state.languagePref) { location.reload(); return false; } // new language: start over in it
          toast(t("settings.saved"));
        } catch (e) { result.className = "test-result bad"; result.textContent = String(e); return false; }
      } },
    ],
  });
}
