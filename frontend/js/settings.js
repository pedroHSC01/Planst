// Settings dialog and the connection indicator in the top bar.
import { invoke, ask } from "./api.js";
import { state } from "./store.js";
import { h, btn, openDialog, toast } from "./util.js";
import { svg } from "./icons.js";
import { THEMES, PALETTES, SIZES, READING, getTheme, setTheme, getOption, setOption, isDark, snapshot, restore } from "./theme.js";
import { STUDY_PREFS, getPref, setPref } from "./prefs.js";
import { LANGUAGES, t } from "./i18n.js";
import { appInfo, checkAndInstall } from "./updates.js";

// Claude Code CLI model aliases and how they are shown
const CLI_MODELS = { sonnet: "Sonnet", opus: "Opus", haiku: "Haiku" };
const modelName = (kind, m) => (kind === "claude-cli" ? CLI_MODELS[m] || m : m);

// "Test connection" sends a tiny request to the active provider.
const TEST_SYSTEM = "You are a concise assistant.";
const TEST_MESSAGE = "Reply only: ok";
const REPO = "https://github.com/pedroHSC01/Planst";
let lastTab = "appearance"; // the tab Settings opens on: the last one used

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

  // ---------- Appearance: applies right away as a preview; "Cancel" puts the old look back ----------
  const before = snapshot();
  const radioRow = (name, items, value, onPick, cls = "choice-row") => h("div", { class: cls, role: "radiogroup" },
    items.map(({ id, label, sub }) => {
      const input = h("input", { type: "radio", name, value: id });
      input.checked = value === id;
      input.addEventListener("change", () => input.checked && onPick(id));
      return h("label", { class: "choice compact" }, input, h("span", {}, h("strong", { text: label }), sub ? h("span", { class: "sub", text: sub }) : null));
    }));

  const previews = [];
  const paletteGrid = h("div", { class: "palette-grid", role: "radiogroup", "aria-label": t("theme.palette.label") },
    PALETTES.map((id) => {
      const input = h("input", { type: "radio", name: "palette", value: id, class: "sr" });
      input.checked = getOption("palette") === id;
      input.addEventListener("change", () => input.checked && setOption("palette", id));
      const preview = h("span", { class: "pal-preview", "data-palette": id, "aria-hidden": "true" },
        h("span", { class: "pal-sheet" }, h("i", { class: "pal-line" }), h("i", { class: "pal-line short" }), h("i", { class: "pal-mark" })),
        h("span", { class: "pal-btn" }));
      previews.push(preview);
      return h("label", { class: "palette" }, input, preview, h("span", { class: "pal-name", text: t(`theme.palette.${id}`) }));
    }));
  const syncPreviews = () => previews.forEach((p) => { p.dataset.theme = isDark() ? "dark" : "light"; });
  syncPreviews();

  const appearancePane = [
    h("fieldset", { class: "field" }, h("legend", { text: t("settings.theme.label") }),
      radioRow("theme", THEMES.map((id) => ({ id, label: t(`theme.${id}`) })), getTheme(), (id) => { setTheme(id); syncPreviews(); }),
      h("p", { class: "hint", text: t("settings.theme.hint") })),
    h("fieldset", { class: "field" }, h("legend", { text: t("theme.palette.label") }), paletteGrid),
    h("fieldset", { class: "field" }, h("legend", { text: t("theme.size.label") }),
      radioRow("size", SIZES.map((id) => ({ id, label: t(`theme.size.${id}`) })), getOption("size"), (id) => setOption("size", id))),
    h("fieldset", { class: "field" }, h("legend", { text: t("theme.reading.label") }),
      radioRow("reading", READING.map((id) => ({ id, label: t(`theme.reading.${id}`), sub: t(`theme.reading.${id}Sub`) })), getOption("reading"), (id) => setOption("reading", id), "choice-row two")),
    h("fieldset", { class: "field" }, h("legend", { text: t("settings.language.label") }),
      radioRow("language", [{ id: "system", label: t("settings.language.system") }, ...LANGUAGES], languageDraft, (id) => { languageDraft = id; }),
      h("p", { class: "hint", text: t("settings.language.hint") })),
  ];

  // ---------- Study: how the AI answers (saved with "Save") ----------
  const studyDraft = { length: getPref("length"), tutor: getPref("tutor") };
  const studyPane = Object.keys(STUDY_PREFS).map((name) => h("fieldset", { class: "field" }, h("legend", { text: t(`study.${name}.label`) }),
    radioRow(`study-${name}`, STUDY_PREFS[name].values.map((id) => ({ id, label: t(`study.${name}.${id}`), sub: t(`study.${name}.${id}Sub`) })), studyDraft[name], (id) => { studyDraft[name] = id; }, "choice-col"),
    h("p", { class: "hint", text: t(`study.${name}.hint`) })));

  // ---------- AI ----------
  const aiPane = [
    h("div", { class: "field" }, h("label", { for: "set-provider", text: t("settings.provider.label") }), select, desc),
    fields,
    h("div", { class: "test-row" }, testBtn, result),
  ];

  // ---------- Search and skills ----------
  const searchBox = h("input", { type: "checkbox", id: "set-web-search" });
  searchBox.checked = webSearchDraft;
  searchBox.addEventListener("change", () => { webSearchDraft = searchBox.checked; });
  const skillsBtn = btn(t("skills.open"), { icon: "file", onClick: async () => {
    try { await invoke("skills_open_folder"); } catch (e) { toast(String(e), { error: true }); }
  } });
  const toolsPane = [
    h("fieldset", { class: "field" }, h("legend", { text: t("webSearch.label") }),
      h("label", { class: "check-row" }, searchBox, h("span", { text: t("webSearch.toggle") })),
      h("p", { class: "hint", text: t("webSearch.hint") })),
    h("fieldset", { class: "field" }, h("legend", { text: t("skills.label") }),
      h("div", { class: "row" }, skillsBtn),
      h("p", { class: "hint", text: t("skills.hint") })),
  ];

  // ---------- About and updates: only the AppImage can update itself ----------
  const autoBox = h("input", { type: "checkbox", id: "set-auto-update" });
  autoBox.checked = autoUpdateDraft;
  autoBox.disabled = !info.updatable;
  autoBox.addEventListener("change", () => { autoUpdateDraft = autoBox.checked; });
  const checkBtn = btn(t("updates.check"), { icon: "refresh", onClick: async () => {
    checkBtn.disabled = true;
    try { await checkAndInstall(); } finally { checkBtn.disabled = false; }
  } });
  checkBtn.disabled = !info.updatable;
  const openLink = (url) => invoke("open_url", { url }).catch((e) => toast(String(e?.message || e), { error: true }));
  const aboutPane = [
    h("div", { class: "about-head" },
      h("img", { src: "img/favicon.png", alt: "", width: "48", height: "48", class: "about-icon" }),
      h("div", {}, h("p", { class: "about-name", text: "Planst" }), h("p", { class: "hint", text: t("updates.version", { version: info.version }) }))),
    h("fieldset", { class: "field" }, h("legend", { text: t("updates.label") }),
      h("label", { class: "check-row" }, autoBox, h("span", { text: t("updates.auto") })),
      h("div", { class: "row" }, checkBtn),
      h("p", { class: "hint", text: info.updatable ? t("updates.hint") : t("updates.notAppImage") })),
    h("div", { class: "row about-links" },
      btn(t("about.changes"), { icon: "external", kind: "ghost small", onClick: () => openLink(`${REPO}/releases`) }),
      btn(t("about.source"), { icon: "external", kind: "ghost small", onClick: () => openLink(REPO) }),
      btn(t("about.issue"), { icon: "external", kind: "ghost small", onClick: () => openLink(`${REPO}/issues/new`) })),
  ];

  // ---------- Tabs ----------
  const TABS = [
    { id: "appearance", icon: "sun", body: appearancePane },
    { id: "ai", icon: "sparkle", body: aiPane },
    { id: "study", icon: "note", body: studyPane },
    { id: "tools", icon: "link", body: toolsPane },
    { id: "about", icon: "sliders", body: aboutPane },
  ];
  const panes = TABS.map((tab) => h("section", { class: "set-pane", id: `set-pane-${tab.id}`, role: "tabpanel", "aria-labelledby": `set-tab-${tab.id}`, hidden: true },
    h("h3", { class: "set-pane-title", text: t(`settings.tab.${tab.id}`) }), tab.body));
  const tabBtns = TABS.map((tab) => h("button", {
    type: "button", role: "tab", id: `set-tab-${tab.id}`, class: "set-tab", "aria-controls": `set-pane-${tab.id}`, html: svg(tab.icon, 18),
  }, h("span", { text: t(`settings.tab.${tab.id}`) })));
  const show = (i) => {
    lastTab = TABS[i].id;
    tabBtns.forEach((b, k) => { b.setAttribute("aria-selected", String(k === i)); b.tabIndex = k === i ? 0 : -1; });
    panes.forEach((p, k) => { p.hidden = k !== i; });
  };
  tabBtns.forEach((b, i) => {
    b.addEventListener("click", () => show(i));
    b.addEventListener("keydown", (e) => {
      const d = { ArrowDown: 1, ArrowRight: 1, ArrowUp: -1, ArrowLeft: -1 }[e.key];
      if (!d) return;
      e.preventDefault();
      const next = (i + d + TABS.length) % TABS.length;
      show(next);
      tabBtns[next].focus();
    });
  });
  show(Math.max(0, TABS.findIndex((tab) => tab.id === lastTab)));

  let saved = false;
  const { dlg } = openDialog({
    title: t("settings.title"),
    cls: "settings wide",
    body: [h("div", { class: "set-layout" }, h("nav", { class: "set-nav", role: "tablist", "aria-orientation": "vertical", "aria-label": t("settings.title") }, tabBtns), h("div", { class: "set-panes" }, panes))],
    actions: [
      { label: t("common.cancel"), kind: "ghost" },
      { label: t("common.save"), kind: "primary", onClick: async () => {
        try {
          await persist({ withLanguage: true });
          for (const name of Object.keys(studyDraft)) setPref(name, studyDraft[name]);
          saved = true;
          if (languageDraft !== state.languagePref) { location.reload(); return false; } // new language: start over in it
          toast(t("settings.saved"));
        } catch (e) {
          show(TABS.findIndex((tab) => tab.id === "ai"));
          result.className = "test-result bad"; result.textContent = String(e); return false;
        }
      } },
    ],
  });
  // closed without saving (Cancel, Esc): the appearance goes back to what it was
  dlg.addEventListener("close", () => { if (!saved) restore(before); });
}
