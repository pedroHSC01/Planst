// materials.js: the notebook's auxiliary materials: videos, pages and other resources from outside the
// sources. The AI adds them a few at a time through ```aux blocks in its chat answers (see
// skills/shared/aux-materials.md); the student can ask for more or add their own links.
import { ask, invoke } from "./api.js";
import { state, emit, save } from "./store.js";
import { h, btn, iconBtn, toast, openDialog, uid } from "./util.js";
import { hasActive } from "./overview.js";
import { buildSourcesBlock, studioSystem, auxSuggestPrompt } from "./prompts.js";
import { parseJsonFromText } from "./practice.js";
import { svg } from "./icons.js";
import { t } from "./i18n.js";

/** Kinds of auxiliary material and their icon (a name from icons.js). Labels: aux.kind.<kind>. */
export const AUX_KINDS = { video: "video", page: "globe", article: "article", book: "book", course: "cap", exercise: "pencil", tool: "wrench" };
/** Answers that must go by before the AI adds another item on its own. */
export const AUTO_GAP = 3;
/** Items one answer may add when the student asked for materials. */
export const ASKED_MAX = 5;
const SUGGEST_COUNT = 3;
const SHOW = 5;
const DISMISSED_MAX = 100;

let suggesting = null; // the notebook a "Suggest more" is running for
let showAll = false;

const str = (v, max) => String(v ?? "").replace(/\s+/g, " ").trim().slice(0, max);
const isHttp = (u) => /^https?:\/\/[^\s/$.?#][^\s]*$/i.test(u);

/** Cleans one item from the AI. Returns null when it has no title. */
export function normalizeItem(raw) {
  if (!raw || typeof raw !== "object") return null;
  const title = str(raw.title, 140);
  if (!title) return null;
  const url = isHttp(str(raw.url, 600)) ? str(raw.url, 600) : "";
  return {
    kind: AUX_KINDS[raw.kind] ? raw.kind : "page",
    title,
    search: str(raw.search, 200) || (url ? "" : title),
    url,
    why: str(raw.why, 300),
    topic: str(raw.topic, 80),
    asked: raw.asked === true,
  };
}

const AUX_BLOCK = /```aux[^\n]*\n([\s\S]*?)(?:```|$)/g;

/** Items of the ```aux blocks of an answer: one JSON object per line (a JSON array works too). */
export function parseAuxText(body) {
  const out = [];
  const text = String(body || "").trim();
  const push = (v) => (Array.isArray(v) ? v : [v]).forEach((x) => { const n = normalizeItem(x); if (n) out.push(n); });
  try { push(JSON.parse(text)); return out; } catch { /* one object per line */ }
  for (const line of text.split("\n")) {
    const l = line.trim().replace(/,$/, "");
    if (!l.startsWith("{")) continue;
    try { push(JSON.parse(l)); } catch { /* a broken line is skipped */ }
  }
  return out;
}
export function parseAuxBlocks(text) {
  return [...String(text || "").matchAll(AUX_BLOCK)].flatMap((m) => parseAuxText(m[1]));
}

/** The answer without its ```aux blocks, for copying and saving as a note. */
export function stripAux(text) {
  return String(text || "").replace(AUX_BLOCK, "").replace(/\n{3,}/g, "\n\n").trim();
}

/** Comparison key: the title without accents, case or punctuation. */
export const auxKey = (title) => String(title).normalize("NFD").replace(/[̀-ͯ]/g, "").toLowerCase().replace(/[^a-z0-9]+/g, " ").trim();

function isKnown(nb, item) {
  const k = auxKey(item.title);
  return nb.aux.some((m) => auxKey(m.title) === k || (item.url && m.url === item.url)) || nb.auxDismissed.includes(k);
}

/** Items that are neither in the list nor removed by the student, without repeats. */
export function fresh(nb, items) {
  const seen = new Set();
  return items.filter((i) => {
    const k = auxKey(i.title);
    if (seen.has(k) || isKnown(nb, i)) return false;
    seen.add(k);
    return true;
  });
}

function addItems(nb, items, origin) {
  const now = new Date().toISOString();
  const added = items.map(({ asked, ...i }) => ({ id: uid("a"), ...i, origin, addedAt: now, seen: false }));
  nb.aux.unshift(...added.reverse());
  save(nb);
  if (nb === state.notebook) emit("aux");
  findLinks(nb, added);
  return added;
}

// ---------- real links ----------
const finding = new Map(); // item -> Promise<string> while its link is being looked up

/**
 * Gives an item without a link the best result of its search: the first YouTube video for a
 * video, the first web result for the rest. The AI should already send real links (it has the
 * web_search tool), but a model that can't search, or an item from an older version, comes with
 * only a search. Returns the link, or "" when nothing was found (the item keeps its search).
 */
export function findLink(item, nb = state.notebook) {
  if (item.url) return Promise.resolve(item.url);
  if (finding.has(item)) return finding.get(item);
  const p = (async () => {
    try {
      const hits = await invoke("web_search", { query: item.search || item.title, kind: item.kind === "video" ? "video" : "web" });
      const hit = (hits || []).find((x) => isHttp(x.url));
      if (!hit) return "";
      item.url = hit.url;
      item.found = true; // found by the app's search, not given by the AI
      if (nb) save(nb);
      return hit.url;
    } catch { return ""; } finally {
      finding.delete(item);
      if (nb && nb === state.notebook) emit("aux");
    }
  })();
  finding.set(item, p);
  if (nb === state.notebook) emit("aux");
  return p;
}

/** Looks up the links of new items one after the other, in the background. */
async function findLinks(nb, items) {
  for (const item of items) if (!item.url) await findLink(item, nb);
}

/**
 * Takes the ```aux items of a finished chat answer, keeping the list growing slowly: at most one
 * item, and only after AUTO_GAP answers without one. When the student asked for materials (the AI
 * marks the items with "asked": true) up to ASKED_MAX go in at once. Returns the items added.
 */
export function ingestAnswer(nb, text) {
  nb.auxGap = (Number.isFinite(nb.auxGap) ? nb.auxGap : AUTO_GAP) + 1;
  const items = parseAuxBlocks(text);
  if (!items.length) return [];
  const asked = items.some((i) => i.asked);
  if (!asked && nb.auxGap < AUTO_GAP) return [];
  const picked = fresh(nb, items).slice(0, asked ? ASKED_MAX : 1);
  if (!picked.length) return [];
  nb.auxGap = 0;
  return addItems(nb, picked, "ai");
}

/** Where an item opens: its own link, or (when no link could be found) a YouTube or web search. */
export function auxHref(item) {
  if (item.url) return item.url;
  const q = encodeURIComponent(item.search || item.title);
  return item.kind === "video" ? `https://www.youtube.com/results?search_query=${q}` : `https://www.google.com/search?q=${q}`;
}

function whereLabel(item) {
  if (item.url) {
    try { return new URL(item.url).hostname.replace(/^www\./, ""); } catch { return item.url; }
  }
  if (finding.has(item)) return t("aux.finding");
  return t(item.kind === "video" ? "aux.searchYoutube" : "aux.searchWeb");
}

export async function openAux(item) {
  if (!item.url) await findLink(item);
  try { await invoke("open_url", { url: auxHref(item) }); } catch (e) { toast(String(e?.message || e), { error: true }); return; }
  if (!item.seen) {
    item.seen = true;
    save();
    emit("aux");
  }
}

function removeItem(item) {
  const nb = state.notebook;
  const idx = nb.aux.indexOf(item);
  if (idx < 0) return;
  nb.aux.splice(idx, 1);
  const k = auxKey(item.title);
  const dismissed = item.origin === "ai" && !nb.auxDismissed.includes(k);
  if (dismissed) nb.auxDismissed = [k, ...nb.auxDismissed].slice(0, DISMISSED_MAX);
  save();
  emit("aux");
  toast(t("aux.removed"), { action: { label: t("studio.undo"), onClick: () => {
    nb.aux.splice(Math.min(idx, nb.aux.length), 0, item);
    if (dismissed) nb.auxDismissed = nb.auxDismissed.filter((x) => x !== k);
    save(nb);
    emit("aux");
  } } });
}

// ---------- "Suggest more" and "Add link" ----------
async function suggestMore() {
  const nb = state.notebook;
  if (suggesting) return;
  if (!hasActive(nb)) { toast(t("aux.needSources")); return; }
  suggesting = nb;
  emit("aux");
  try {
    const { block } = buildSourcesBlock(nb.sources);
    const raw = await ask({ system: studioSystem(block), messages: [{ role: "user", content: auxSuggestPrompt(nb.aux, SUGGEST_COUNT, nb.overview?.topics || []) }], webSearch: true });
    let obj;
    try { obj = parseJsonFromText(raw); } catch { throw new Error(t("aux.badFormat")); }
    const list = (Array.isArray(obj) ? obj : obj?.materials || []).map(normalizeItem).filter(Boolean);
    const picked = fresh(nb, list).slice(0, SUGGEST_COUNT);
    if (!picked.length) { toast(t("aux.nothingNew")); return; }
    addItems(nb, picked, "ai");
    toast(t("aux.added", { count: picked.length }));
  } catch (e) {
    if (e.name !== "Cancelled") toast(`${t("aux.title")}: ${e.message}`, { error: true });
  } finally {
    suggesting = null;
    if (nb === state.notebook) emit("aux");
  }
}

/** Adds the student's own link; the title comes from the page when it isn't given. */
export async function addLink(url, title = "") {
  const nb = state.notebook;
  const p = await invoke("link_preview", { url });
  const item = { kind: p.kind === "video" ? "video" : "page", title: str(title, 140) || str(p.title, 140) || p.url, search: "", url: p.url, why: "", topic: "" };
  if (nb.aux.some((m) => m.url === item.url)) { toast(t("aux.duplicate")); return null; }
  showAll = false;
  return addItems(nb, [item], "user")[0];
}

export function addLinkDialog(prefill = "") {
  const url = h("input", { type: "url", id: "aux-url", value: prefill, placeholder: "https://…", autocomplete: "off", spellcheck: "false" });
  const title = h("input", { type: "text", id: "aux-title", maxlength: "140", placeholder: t("aux.link.titlePlaceholder") });
  const msg = h("p", { class: "field-msg", role: "alert" });
  openDialog({
    title: t("aux.link.title"),
    body: [h("p", { class: "hint", text: t("aux.link.help") }),
      h("label", { for: "aux-url", text: t("aux.link.urlLabel") }), url,
      h("label", { for: "aux-title", text: t("aux.link.titleLabel") }), title, msg],
    actions: [
      { label: t("common.cancel"), kind: "ghost" },
      { label: t("aux.link.add"), kind: "primary", onClick: async () => {
        if (!url.value.trim()) { msg.textContent = t("aux.link.empty"); url.focus(); return false; }
        msg.textContent = t("aux.link.checking");
        try {
          const item = await addLink(url.value, title.value);
          if (item) toast(t("aux.linkAdded"));
        } catch (e) { msg.textContent = String(e?.message || e); return false; }
      } },
    ],
  });
  for (const input of [url, title]) {
    input.addEventListener("keydown", (e) => { if (e.key === "Enter") { e.preventDefault(); input.closest("dialog").querySelector(".btn.primary").click(); } });
  }
  setTimeout(() => url.focus(), 30);
}

// ---------- rendering ----------
/** The card that replaces the ```aux block of a chat answer: the items that answer added (`ids`) and are still in the list. */
export function renderAuxInline(ids) {
  const nb = state.notebook;
  if (!nb || !Array.isArray(ids)) return null;
  const items = ids.map((id) => nb.aux.find((m) => m.id === id)).filter(Boolean);
  if (!items.length) return null;
  return h("div", { class: "aux-inline" },
    h("p", { class: "aux-inline-head", text: t("aux.inlineHead", { count: items.length }) }),
    items.map((m) => h("button", { type: "button", class: "aux-chip", title: whereLabel(m), onClick: () => openAux(m) },
      h("span", { class: "aux-chip-ico", html: svg(AUX_KINDS[m.kind] || "link", 16) }),
      h("span", { class: "aux-chip-title", text: m.title }),
      h("span", { class: "aux-chip-where", text: whereLabel(m) }))));
}

function itemRow(m) {
  const canBeSource = m.url && m.kind !== "video";
  return h("li", { class: `aux-item${m.seen ? "" : " new"}` },
    h("button", { type: "button", class: "aux-open", title: [t("aux.openTitle", { where: whereLabel(m) }), m.why].filter(Boolean).join("\n"), onClick: () => openAux(m) },
      h("span", { class: "aux-ico", html: svg(AUX_KINDS[m.kind] || "link", 18) }),
      h("span", { class: "aux-main" },
        h("span", { class: "aux-title" }, m.title, m.seen ? null : h("span", { class: "aux-new", text: t("aux.new") })),
        h("span", { class: "aux-meta", text: [t(`aux.kind.${m.kind}`), whereLabel(m), m.origin === "user" ? t("aux.yours") : ""].filter(Boolean).join(" · ") }),
        // the reason shows while the item is new; afterwards it stays in the tooltip, so the list stays short
        m.why && !m.seen ? h("span", { class: "aux-why", text: m.why }) : null)),
    canBeSource ? iconBtn("file", t("aux.useAsSource"), () => emit("sources:addUrl", { url: m.url })) : null,
    iconBtn("trash", t("aux.remove", { title: m.title }), () => removeItem(m), "danger-hover"));
}

/** The "Auxiliary materials" section at the bottom of the Sources panel. */
export function auxSection(nb) {
  const items = nb.aux;
  const busy = suggesting === nb;
  const sec = h("section", { class: "aux", "aria-labelledby": "aux-title" },
    h("div", { class: "aux-head" },
      h("h3", { id: "aux-title", class: "aux-heading", text: t("aux.title") }),
      items.length ? h("span", { class: "aux-count", text: String(items.length) }) : null));
  if (!items.length) sec.append(h("p", { class: "empty-note", text: t("aux.empty") }));
  else {
    const shown = showAll ? items : items.slice(0, SHOW);
    sec.append(h("ul", { class: "aux-list" }, shown.map(itemRow)));
    if (items.length > SHOW) {
      sec.append(btn(showAll ? t("aux.showLess") : t("aux.showAll", { count: items.length }), { kind: "ghost small", cls: "aux-more", onClick: () => { showAll = !showAll; emit("aux"); } }));
    }
  }
  const suggest = btn(busy ? t("aux.suggesting") : t("aux.suggest"), { icon: "sparkle", kind: "small", onClick: suggestMore, title: t("aux.suggestTitle", { count: SUGGEST_COUNT }) });
  if (busy || !hasActive(nb)) suggest.disabled = true;
  if (busy) suggest.prepend(h("span", { class: "spinner", "aria-hidden": "true" }));
  sec.append(h("div", { class: "aux-actions" }, suggest, btn(t("aux.addLink"), { icon: "link", kind: "small", onClick: () => addLinkDialog() })));
  return sec;
}

export function resetAuxView() {
  showAll = false;
}
