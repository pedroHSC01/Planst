// Tauri mock for testing the frontend in a browser. Only loaded when window.__TAURI__ does not exist.
const LS = window.localStorage;
const listeners = {};
const timers = new Map();
let pickCount = 0;

const emit = (name, payload) => (listeners[name] || []).forEach((fn) => fn({ payload }));
const nowISO = () => new Date().toISOString();
const get = (k, d) => { try { return JSON.parse(LS.getItem(k)) ?? d; } catch { return d; } };
const ids = () => get("mock:ids", []);
const newId = () => Date.now().toString(36) + Math.random().toString(36).slice(2, 6);

// Like the Rust side: "system" follows the browser language, anything unknown becomes "system".
// Provider texts stay in English here: the real catalog is localized by Rust.
const LANGS = ["system", "pt-BR", "en"];
const effective = (lang) => (lang === "pt-BR" || lang === "en" ? lang : String(navigator.language || "").toLowerCase().startsWith("pt") ? "pt-BR" : "en");

const TEXT = `Photosynthesis is the process by which plants, algae and some bacteria convert light energy into chemical energy. It takes place in the chloroplasts, organelles that contain chlorophyll, the green pigment that mainly absorbs red and blue light.

The overall equation is: 6 CO2 + 6 H2O + light → C6H12O6 + 6 O2. The glucose produced feeds the plant and serves as raw material, and the oxygen is released into the atmosphere.

[[page 1]]

The process has two phases. In the light phase, which happens in the thylakoid membranes, light splits water molecules (photolysis), releasing oxygen and producing ATP and NADPH. In the dark phase, also called the Calvin cycle, which happens in the stroma, CO2 is fixed and used with ATP and NADPH to build glucose.

Factors such as light intensity, CO2 concentration and temperature limit the speed of photosynthesis. The light compensation point is the intensity at which photosynthesis equals cellular respiration.

[[page 2]]

C4 plants, such as corn and sugarcane, have an adaptation that concentrates CO2 around the enzyme rubisco, reducing photorespiration in hot climates. CAM plants, such as cacti, open their stomata at night to save water.`;

const OVERVIEW = { suggestedTitle: "Photosynthesis", icon: "leaf", summary: "The material explains how plants convert light into chemical energy in the chloroplasts [F1, p. 1]. It describes the light phase and the Calvin cycle [F1, p. 2] and the C4 and CAM adaptations [F1, p. 3].", topics: ["Chloroplasts and chlorophyll", "Overall equation", "Light phase", "Calvin cycle", "Limiting factors", "C4 and CAM plants"], questions: ["Where does each phase of photosynthesis happen?", "What limits the speed of photosynthesis?", "What is the difference between C4 and CAM plants?"] };

const CARDS = { cards: [
  { front: "Where does photosynthesis happen in plant cells?", back: "In the chloroplasts, organelles that contain chlorophyll.", source: "[F1, p. 1]", topic: "Chloroplasts" },
  { front: "Which pigment absorbs light in photosynthesis?", back: "Chlorophyll, which mainly absorbs red and blue light.", source: "[F1, p. 1]", topic: "Chloroplasts" },
  { front: "What happens in the photolysis of water?", back: "Light splits the water, releasing O2 and producing ATP and NADPH.", source: "[F1, p. 2]", topic: "Light phase" },
  { front: "Where does the Calvin cycle happen?", back: "In the stroma of the chloroplast, fixing CO2 to form glucose.", source: "[F1, p. 2]", topic: "Calvin cycle" },
  { front: "Mitosis produces ___ identical daughter cells.", back: "Two genetically identical daughter cells.", source: "[F1]", topic: "Cell division" },
  { front: "Compare C4 and CAM plants.", back: "C4 plants concentrate CO2 around rubisco; CAM plants open their stomata at night.", source: "[F1, p. 3]", topic: "Adaptations" },
] };

const QUIZ = { questions: [
  { question: "In which structure does the Calvin cycle happen?", options: ["Thylakoids", "Stroma", "Mitochondria", "Nucleus"], answer: 1, hint: "It is the fluid space of the chloroplast.", explanation: "The Calvin cycle happens in the stroma [F1, p. 2].", whyWrong: ["The light phase happens in the thylakoids.", "", "Mitochondria do cellular respiration.", "The nucleus holds the DNA."], topic: "Calvin cycle", source: "[F1, p. 2]" },
  { question: "What does the photolysis of water release?", options: ["CO2", "Glucose", "Oxygen", "Starch"], answer: 2, hint: "It is the gas we breathe.", explanation: "Light splits water and releases O2 [F1, p. 2].", whyWrong: ["CO2 is consumed, not released.", "Glucose forms in the Calvin cycle.", "", "Starch is a reserve, made later."], topic: "Light phase", source: "[F1, p. 2]" },
  { question: "Which plant uses the CAM pathway?", options: ["Corn", "Sugarcane", "Cactus", "Fern"], answer: 2, hint: "It lives in dry environments.", explanation: "Cacti open their stomata at night [F1, p. 3].", whyWrong: ["Corn is C4.", "Sugarcane is C4.", "", "Ferns are C3."], topic: "Adaptations", source: "[F1, p. 3]" },
  { question: "Which pigment absorbs light in photosynthesis?", options: ["Melanin", "Hemoglobin", "Chlorophyll", "Carotene only"], answer: 2, hint: "It gives the green color.", explanation: "Chlorophyll absorbs red and blue light [F1, p. 1].", whyWrong: ["Melanin is a skin pigment.", "Hemoglobin carries O2 in the blood.", "", "Carotenoids help, but the main one is chlorophyll."], topic: "Chloroplasts", source: "[F1, p. 1]" },
] };

const MINDMAP = { root: { title: "Photosynthesis", children: [
  { title: "Where it happens", source: "F1", children: [{ title: "Chloroplasts", children: [] }, { title: "Chlorophyll", children: [] }] },
  { title: "Light phase", source: "F1", children: [{ title: "Thylakoids", children: [] }, { title: "Photolysis of water", children: [] }, { title: "ATP and NADPH", children: [] }] },
  { title: "Calvin cycle", source: "F1", children: [{ title: "Stroma", children: [] }, { title: "CO2 fixation", children: [] }] },
  { title: "Adaptations", source: "F1", children: [{ title: "C4 plants", children: [] }, { title: "CAM plants", children: [] }] },
] } };

const MD = `## Summary

Photosynthesis converts light into chemical energy in the chloroplasts [F1, p. 1]. It has two very distinct phases [F1, p. 2].

| Phase | Where | Product |
|---|---|---|
| Light | Thylakoids | ATP, NADPH and O2 |
| Calvin | Stroma | Glucose |

\`\`\`followups
How does light affect the speed of photosynthesis?
What are C4 plants?
How does it relate to cellular respiration?
\`\`\``;

const GUIDED = `Let's start with a quick diagnosis: what do you already know about how plants get energy?

\`\`\`path
[x] 1. Diagnosis
[ ] 2. Where photosynthesis happens
[ ] 3. Light phase
[ ] 4. Calvin cycle
\`\`\`

Quick commands: "easier", "harder", "another example", "skip it", "summarize", "quiz me", "just the answer", "back to the path".

Check question: what do you think a plant needs to get from its environment to do photosynthesis?`;

const AUX_ONE = '```aux\n{"kind": "video", "title": "Photosynthesis animated", "search": "photosynthesis animation calvin cycle", "why": "Seeing the two phases moving makes them easier to remember.", "topic": "Calvin cycle"}\n```';
const AUX_ASKED = '```aux\n' + [
  { kind: "page", title: "Photosynthesis on Wikipedia", url: "https://en.wikipedia.org/wiki/Photosynthesis", why: "A full reference with diagrams.", topic: "Overview", asked: true },
  { kind: "exercise", title: "Photosynthesis practice questions", search: "photosynthesis practice questions high school", why: "Practice with exam-style questions.", topic: "Review", asked: true },
].map((o) => JSON.stringify(o)).join("\n") + "\n```";
const AUX_SUGGEST = { materials: [
  { kind: "video", title: "Light and dark phases in 10 minutes", search: "light phase dark phase photosynthesis class", why: "A short class that goes over both phases.", topic: "Phases" },
  { kind: "article", title: "C4 and CAM plants compared", search: "C4 vs CAM plants comparison", why: "Goes deeper into the adaptations in F1.", topic: "Adaptations" },
  { kind: "tool", title: "Photosynthesis simulator", search: "photosynthesis interactive simulation", why: "Change light and CO2 and watch the rate change.", topic: "Limiting factors" },
] };

/** Canned answers, picked by markers of the English skill texts in frontend/skills/. */
function pickReply(system, msgs) {
  const last = msgs[msgs.length - 1]?.content || "";
  const has = (s) => last.includes(s);
  const json = (obj) => "```json\n" + JSON.stringify(obj) + "\n```";
  if (has("Reply only: ok")) return "ok";
  if (has("overview of this notebook")) return json(OVERVIEW);
  if (has("Create **flashcards**")) return json(CARDS);
  if (has("Create a **quiz**")) return json(QUIZ);
  if (has("Create a **Mind map**")) return json(MINDMAP);
  if (has("auxiliary materials for this notebook")) return json(AUX_SUGGEST);
  if (has("got this quiz question wrong") || has("got this flashcard wrong")) {
    return "The right answer comes straight from the sources [F1, p. 2]. Think of it this way: the light phase **captures** energy, and the Calvin cycle **uses** that energy to make sugar.\n\nTip: light = light phase, Calvin = construction.";
  }
  if (system.includes("Guided Learning")) return GUIDED;
  if (has("Create a **")) return MD.replace(/```followups[\s\S]*?```/, "").trim();
  if (/materials|videos|materiais|vídeos/i.test(last)) return `Here are some materials to go further.\n\n${AUX_ASKED}`;
  return `${MD}\n\n${AUX_ONE}`;
}

function stream(requestId, text) {
  let i = 0;
  const tick = () => {
    if (i >= text.length) { timers.delete(requestId); emit("ai-done", { requestId, text }); return; }
    const n = 6 + Math.floor(Math.random() * 10);
    emit("ai-chunk", { requestId, text: text.slice(i, i + n) });
    i += n;
    timers.set(requestId, setTimeout(tick, 18));
  };
  timers.set(requestId, setTimeout(tick, 200));
}

const preset = (id, label, kind, extra) => ({ id, label, kind, description: "", needsKey: true, keyHint: "", keyUrl: "", defaultBaseUrl: "", editableBaseUrl: false, local: false, models: [], defaultModel: "", ...extra });
const CATALOG = [
  preset("claude-cli", "Claude Code CLI", "claude-cli", { description: "Uses your Claude Pro or Max subscription, through the Claude Code installed on this computer.", needsKey: false, local: true, models: ["sonnet", "opus", "haiku"], defaultModel: "sonnet" }),
  preset("anthropic", "Anthropic API", "anthropic", { description: "Anthropic API key. Billed separately from the subscription.", keyHint: "sk-ant-…", keyUrl: "https://console.anthropic.com/settings/keys", defaultBaseUrl: "https://api.anthropic.com", models: ["claude-sonnet-5-5", "claude-opus-5-5", "claude-haiku-5-5"], defaultModel: "claude-sonnet-5-5" }),
  preset("openai", "OpenAI", "openai", { description: "OpenAI API key. Billed by usage.", keyHint: "sk-…", keyUrl: "https://platform.openai.com/api-keys", defaultBaseUrl: "https://api.openai.com/v1" }),
  preset("gemini", "Google Gemini", "openai", { description: "Key from Google AI Studio. Has a free quota.", keyHint: "AIza…", keyUrl: "https://aistudio.google.com/apikey", defaultBaseUrl: "https://generativelanguage.googleapis.com/v1beta/openai" }),
  preset("openrouter", "OpenRouter", "openai", { description: "One key for many models from many makers.", keyHint: "sk-or-…", keyUrl: "https://openrouter.ai/keys", defaultBaseUrl: "https://openrouter.ai/api/v1" }),
  preset("deepseek", "DeepSeek", "openai", { description: "DeepSeek API key. Good cost per use.", keyHint: "sk-…", keyUrl: "https://platform.deepseek.com/api_keys", defaultBaseUrl: "https://api.deepseek.com/v1" }),
  preset("groq", "Groq", "openai", { description: "Groq API key. Very fast answers and a free quota.", keyHint: "gsk_…", keyUrl: "https://console.groq.com/keys", defaultBaseUrl: "https://api.groq.com/openai/v1" }),
  preset("mistral", "Mistral", "openai", { description: "Mistral API key.", keyHint: "", keyUrl: "https://console.mistral.ai/api-keys", defaultBaseUrl: "https://api.mistral.ai/v1" }),
  preset("ollama", "Ollama (local)", "openai", { description: "Models running on your computer, sending nothing to the internet. Ollama must be open.", needsKey: false, defaultBaseUrl: "http://localhost:11434/v1", editableBaseUrl: true, local: true }),
  preset("lmstudio", "LM Studio (local)", "openai", { description: "Models running on your computer through LM Studio. Turn on its local server.", needsKey: false, defaultBaseUrl: "http://localhost:1234/v1", editableBaseUrl: true, local: true }),
  preset("custom", "Other OpenAI-compatible", "openai", { description: "Any server with an API in the OpenAI format.", needsKey: false, editableBaseUrl: true }),
];
const maskKey = (k) => (!k ? "" : k.length > 8 ? `${k.slice(0, 4)}…${k.slice(-4)}` : "…");
const loadSettings = () => {
  const s = get("mock:settings2", null) || {};
  return {
    provider: s.provider || "claude-cli", maxTokens: s.maxTokens || 16000,
    language: LANGS.includes(s.language) ? s.language : "system",
    autoUpdate: s.autoUpdate !== false, webSearch: s.webSearch !== false,
    providers: s.providers || { "claude-cli": { model: "sonnet", cliPath: "" } },
  };
};

const handlers = {
  list_notebooks: () => ids().map((id) => get(`mock:nb:${id}`, null)).filter(Boolean)
    .map((n) => ({ id: n.id, title: n.title, icon: n.icon, emoji: n.emoji, updatedAt: n.updatedAt, sourceCount: n.sources.length, noteCount: n.notes.length }))
    .sort((a, b) => b.updatedAt.localeCompare(a.updatedAt)),
  create_notebook: ({ title }) => {
    const id = newId();
    const nb = { schema: 2, id, title, icon: "notebook", createdAt: nowISO(), updatedAt: nowISO(), sources: [], chats: { notebook: [], guided: [] }, notes: [], overview: null };
    LS.setItem(`mock:nb:${id}`, JSON.stringify(nb));
    LS.setItem("mock:ids", JSON.stringify([...ids(), id]));
    return nb;
  },
  load_notebook: ({ id }) => get(`mock:nb:${id}`, null),
  save_notebook: ({ notebook }) => { LS.setItem(`mock:nb:${notebook.id}`, JSON.stringify(notebook)); return null; },
  delete_notebook: ({ id }) => { LS.removeItem(`mock:nb:${id}`); LS.setItem("mock:ids", JSON.stringify(ids().filter((x) => x !== id))); return null; },
  pick_source_files: () => [`/home/user/Documents/photosynthesis${pickCount++ ? `-${pickCount}` : ""}.pdf`],
  extract_text: ({ path }) => ({ title: path.split("/").pop(), kind: "pdf", text: TEXT, chars: TEXT.length }),
  fetch_url: ({ url }) => {
    if (/youtube\.com|youtu\.be|vimeo\.com/i.test(url)) throw new Error("Videos have no text to study from, so they can't be a source.");
    const full = /^https?:\/\//i.test(url) ? url : `https://${url}`;
    return { title: "Photosynthesis - Encyclopedia", kind: "web", text: TEXT.replace(/\[\[page \d\]\]\n\n/g, ""), chars: TEXT.length, url: full };
  },
  link_preview: ({ url }) => {
    const full = /^https?:\/\//i.test(url) ? url : `https://${url}`;
    const video = /youtube\.com|youtu\.be|vimeo\.com/i.test(full);
    return { title: video ? "Photosynthesis in 3 minutes" : "A useful page", site: new URL(full).hostname, kind: video ? "video" : "page", url: full };
  },
  open_url: ({ url }) => { window.__opened = [...(window.__opened || []), url]; return null; },
  save_text_file: ({ defaultName, content }) => {
    const a = Object.assign(document.createElement("a"), { href: URL.createObjectURL(new Blob([content], { type: "text/plain" })), download: defaultName });
    a.click();
    return `/home/user/Downloads/${defaultName}`;
  },
  ai_providers: () => CATALOG,
  get_settings: () => {
    const raw = loadSettings();
    const providers = {};
    for (const [id, p] of Object.entries(raw.providers)) providers[id] = { ...p, ...(p.apiKey !== undefined ? { apiKey: maskKey(p.apiKey), apiKeySet: !!p.apiKey } : {}) };
    return { ...raw, providers, effectiveLanguage: effective(raw.language) };
  },
  save_settings: ({ settings }) => {
    const old = loadSettings();
    const providers = {};
    for (const [id, p] of Object.entries(settings.providers || {})) {
      const { apiKeySet, ...rest } = p || {};
      if (typeof rest.apiKey === "string" && rest.apiKey.includes("…")) rest.apiKey = old.providers[id]?.apiKey || "";
      providers[id] = rest;
    }
    const language = LANGS.includes(settings.language) ? settings.language : "system"; // effectiveLanguage is ignored
    LS.setItem("mock:settings2", JSON.stringify({ provider: settings.provider, maxTokens: settings.maxTokens || 16000, language, autoUpdate: settings.autoUpdate !== false, webSearch: settings.webSearch !== false, providers }));
    return null;
  },
  ai_status: () => {
    const s = loadSettings();
    const p = CATALOG.find((x) => x.id === s.provider) || CATALOG[0];
    const c = s.providers[p.id] || {};
    const model = c.model || p.defaultModel || "";
    const baseUrl = p.editableBaseUrl ? (c.baseUrl || p.defaultBaseUrl) : p.defaultBaseUrl || null;
    const keySet = !!c.apiKey;
    let ready, detail;
    if (p.kind === "claude-cli") { ready = true; detail = "Claude Code 2.0.0 at /usr/local/bin/claude"; }
    else if (p.needsKey && !keySet) { ready = false; detail = "The API key is missing"; }
    else if (!model) { ready = false; detail = "Choose a model"; }
    else { ready = !!baseUrl; detail = baseUrl ? `Using ${baseUrl}` : "The address is missing"; }
    return { provider: p.id, label: p.label, kind: p.kind, model: model || null, ready, detail,
      cliFound: p.kind === "claude-cli", cliPath: p.kind === "claude-cli" ? "/usr/local/bin/claude" : null,
      cliVersion: p.kind === "claude-cli" ? "2.0.0" : null, apiKeySet: keySet, baseUrl };
  },
  ai_list_models: ({ provider }) => {
    const p = CATALOG.find((x) => x.id === provider);
    if (p?.models?.length) return [...p.models].sort();
    return ["gemma3:4b", "llama3.2", "mistral-nemo", "qwen2.5:7b"];
  },
  ai_send: ({ requestId, system, messages, webSearch }) => {
    const reply = pickReply(system, messages);
    // like a model that searched before answering: one "ai-tool" event, then the text
    if (webSearch && reply.includes("```aux")) emit("ai-tool", { requestId, name: "web_search", query: "photosynthesis animation" });
    stream(requestId, reply);
    return null;
  },
  web_search: ({ query, kind }) => {
    window.__searches = [...(window.__searches || []), { query, kind }];
    const slug = encodeURIComponent(String(query).toLowerCase().replace(/\s+/g, "-")).slice(0, 40);
    return kind === "video"
      ? [{ title: `Video: ${query}`, url: `https://www.youtube.com/watch?v=${slug.padEnd(11, "x").slice(0, 11)}`, snippet: "Channel · 10:00" }]
      : [{ title: `Page: ${query}`, url: `https://example.org/${slug}`, snippet: "A page about it." }];
  },
  ai_cancel: ({ requestId }) => { clearTimeout(timers.get(requestId)); timers.delete(requestId); return null; },
  // the browser has no user skills folder: the bundled files are used as they are
  skills_sync: ({ bundled }) => ({ files: bundled, conflicts: [], edited: [] }),
  skills_open_folder: () => { throw new Error("The skills folder only exists in the installed app."); },
  app_info: () => ({ version: "0.1.0", updatable: false }),
  update_check: () => null,
  update_download: () => null,
  app_restart: () => { location.reload(); return null; },
};

window.__TAURI__ = {
  core: { invoke: async (cmd, args) => { if (!handlers[cmd]) throw new Error(`unknown command: ${cmd}`); return handlers[cmd](args || {}); } },
  event: { listen: async (name, fn) => { (listeners[name] ||= []).push(fn); return () => { listeners[name] = listeners[name].filter((f) => f !== fn); }; } },
};
window.__MOCK__ = true;
