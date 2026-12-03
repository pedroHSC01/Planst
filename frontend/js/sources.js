// Sources panel: the list, add/paste/remove, and the reader with page markers.
import { invoke } from "./api.js";
import { state, emit, on, save } from "./store.js";
import { h, btn, iconBtn, toast, openDialog, confirmDialog, fmtChars, basename } from "./util.js";
import { setFlag, setCollapsed } from "./layout.js";
import { t } from "./i18n.js";
import { auxSection, addLink, resetAuxView } from "./materials.js";

const body = () => document.getElementById("sources-body");
// "[[page 3]]" in new sources, "[[página 3]]" in notebooks saved before the English version
const PAGE_SPLIT = /\s*\[\[(?:page|página) (\d+)\]\]\s*/;
let readerId = null;
let progress = []; // {name, status: "reading" | "error", msg, readingMsg}
/** Video sites: a video has no text to study, so its link goes to the auxiliary materials. */
const VIDEO_URL = /^(?:https?:\/\/)?(?:[\w-]+\.)*(?:youtube\.com|youtu\.be|youtube-nocookie\.com|vimeo\.com|dailymotion\.com)(?:[/?#]|$)/i;

export function initSources() {
  on("notebook:open", () => { readerId = null; progress = []; resetAuxView(); setFlag("reader-open", false); render(); });
  on("sources", () => { if (state.notebook) render(); });
  on("aux", () => { if (state.notebook && !readerId) render(); });
  on("sources:addUrl", ({ url }) => addUrl(url));
}

function nextSourceId(nb) {
  const max = nb.sources.reduce((m, s) => Math.max(m, parseInt(String(s.id).slice(1), 10) || 0), 0);
  nb.sourceSeq = Math.max(nb.sourceSeq || 0, max) + 1;
  return `F${nb.sourceSeq}`;
}

export function addSource({ title, kind, text, url }) {
  const nb = state.notebook;
  const src = { id: nextSourceId(nb), title, kind, text, chars: text.length, enabled: true, addedAt: new Date().toISOString() };
  if (url) src.url = url;
  nb.sources.push(src);
  save();
  emit("sources");
  return src;
}

async function addFiles() {
  let paths;
  try { paths = await invoke("pick_source_files"); } catch (e) { toast(String(e), { error: true }); return; }
  if (!paths?.length) return;
  let added = 0;
  for (const path of paths) {
    const item = { name: basename(path), status: "reading" };
    progress.push(item);
    render();
    try {
      const r = await invoke("extract_text", { path });
      if (!r.text || !r.text.trim()) throw new Error(t("sources.noText"));
      addSource({ title: r.title || item.name, kind: r.kind || "text", text: r.text });
      progress = progress.filter((p) => p !== item);
      added++;
    } catch (e) {
      item.status = "error";
      item.msg = String(e?.message || e);
      render();
    }
  }
  render();
  if (added) emit("sources:added");
}

function pasteDialog() {
  const title = h("input", { type: "text", id: "paste-title", value: t("sources.paste.defaultTitle"), maxlength: "80" });
  const text = h("textarea", { id: "paste-text", rows: "10", placeholder: t("sources.paste.placeholder") });
  const msg = h("p", { class: "field-msg", role: "alert" });
  openDialog({
    title: t("sources.paste.title"),
    body: [h("label", { for: "paste-title", text: t("sources.paste.titleLabel") }), title, h("label", { for: "paste-text", text: t("sources.paste.textLabel") }), text, msg],
    actions: [
      { label: t("common.cancel"), kind: "ghost" },
      { label: t("sources.paste.add"), kind: "primary", onClick: () => {
        if (!text.value.trim()) { msg.textContent = t("sources.paste.empty"); text.focus(); return false; }
        addSource({ title: title.value.trim() || t("sources.paste.defaultTitle"), kind: "paste", text: text.value });
        emit("sources:added");
      } },
    ],
  });
  setTimeout(() => text.focus(), 30);
}

/** Downloads a page or PDF from the web and adds it as a source. */
async function addUrl(url) {
  url = String(url || "").trim();
  if (!url) return;
  const nb = state.notebook;
  if (VIDEO_URL.test(url)) { videoAsAux(url); return; }
  if (nb.sources.some((s) => s.url && sameUrl(s.url, url))) { toast(t("sources.url.duplicate")); return; }
  if (readerId) closeReader();
  const item = { name: url.replace(/^https?:\/\//i, ""), status: "reading", readingMsg: t("sources.url.reading") };
  progress.push(item);
  render();
  try {
    const r = await invoke("fetch_url", { url });
    if (!r.text || !r.text.trim()) throw new Error(t("sources.noText"));
    if (nb !== state.notebook) return;
    addSource({ title: r.title || item.name, kind: r.kind || "web", text: r.text, url: r.url || url });
    progress = progress.filter((p) => p !== item);
    render();
    emit("sources:added");
  } catch (e) {
    item.status = "error";
    item.msg = String(e?.message || e);
    if (nb === state.notebook) render();
  }
}

const sameUrl = (a, b) => a.replace(/^https?:\/\/(www\.)?/i, "").replace(/\/$/, "") === b.replace(/^https?:\/\/(www\.)?/i, "").replace(/\/$/, "");

async function videoAsAux(url) {
  const ok = await confirmDialog({ title: t("sources.url.videoTitle"), message: t("sources.url.videoMessage"), confirmLabel: t("sources.url.videoConfirm") });
  if (!ok) return;
  try { if (await addLink(url)) toast(t("aux.linkAdded")); } catch (e) { toast(String(e?.message || e), { error: true }); }
}

function urlDialog() {
  const url = h("input", { type: "url", id: "src-url", placeholder: "https://…", autocomplete: "off", spellcheck: "false" });
  const msg = h("p", { class: "field-msg", role: "alert" });
  openDialog({
    title: t("sources.url.title"),
    body: [h("p", { class: "hint", text: t("sources.url.help") }), h("label", { for: "src-url", text: t("sources.url.label") }), url, msg],
    actions: [
      { label: t("common.cancel"), kind: "ghost" },
      { label: t("sources.url.add"), kind: "primary", onClick: () => {
        if (!url.value.trim()) { msg.textContent = t("sources.url.empty"); url.focus(); return false; }
        addUrl(url.value);
      } },
    ],
  });
  url.addEventListener("keydown", (e) => { if (e.key === "Enter") { e.preventDefault(); url.closest("dialog").querySelector(".btn.primary").click(); } });
  setTimeout(() => url.focus(), 30);
}

async function removeSource(src) {
  const ok = await confirmDialog({
    title: t("sources.remove.title", { id: src.id }), message: t("sources.remove.message", { title: src.title }),
    confirmLabel: t("common.remove"), danger: true,
  });
  if (!ok) return;
  const nb = state.notebook;
  nb.sources = nb.sources.filter((s) => s !== src);
  if (readerId === src.id) closeReader();
  save();
  emit("sources");
}

function toggleSource(src, enabled) {
  src.enabled = enabled;
  save();
  emit("sources");
}

// ---------- rendering ----------
function render() {
  const nb = state.notebook;
  if (!nb) return;
  const root = body();
  root.replaceChildren();
  if (readerId) {
    const src = nb.sources.find((s) => s.id === readerId);
    if (src) { root.append(readerView(src)); return; }
    readerId = null;
    setFlag("reader-open", false);
  }
  root.append(listView(nb));
}

/** "pdf", "text", "md", "pasted text" or "web page", from sources.kind.<kind>; an unknown kind is shown as is. */
function kindLabel(kind) {
  return ["pdf", "text", "md", "paste", "web"].includes(kind) ? t(`sources.kind.${kind}`) : kind;
}

function listView(nb) {
  const wrap = h("div", { class: "src-list-view" });
  wrap.append(h("div", { class: "src-actions" },
    btn(t("sources.add"), { icon: "plus", kind: "primary", onClick: addFiles }),
    btn(t("sources.addUrl"), { icon: "link", onClick: urlDialog }),
    btn(t("sources.pasteText"), { icon: "paste", onClick: pasteDialog })));
  for (const p of progress) {
    wrap.append(h("div", { class: `src-progress ${p.status}`, role: "status" },
      p.status === "reading" ? h("span", { class: "spinner", "aria-hidden": "true" }) : null,
      h("span", { class: "src-progress-txt" }, h("strong", { text: p.name }), h("span", { text: p.status === "reading" ? p.readingMsg || t("sources.reading") : p.msg })),
      p.status === "error" ? iconBtn("close", t("sources.dismiss"), () => { progress = progress.filter((x) => x !== p); render(); }) : null));
  }
  if (!nb.sources.length) {
    wrap.append(h("p", { class: "empty-note", text: t("sources.empty") }), auxSection(nb));
    return wrap;
  }
  const allOn = nb.sources.every((s) => s.enabled);
  const some = nb.sources.some((s) => s.enabled);
  const all = h("input", { type: "checkbox", id: "src-all" });
  all.checked = allOn;
  all.indeterminate = some && !allOn;
  all.addEventListener("change", () => { nb.sources.forEach((s) => (s.enabled = all.checked)); save(); emit("sources"); });
  wrap.append(h("label", { class: "src-all", for: "src-all" }, all, h("span", { text: t("sources.selectAll") })));
  const ul = h("ul", { class: "src-list" });
  for (const s of nb.sources) {
    const cb = h("input", { type: "checkbox", id: `cb-${s.id}`, "aria-label": t("sources.useInAnswers", { id: s.id, title: s.title }) });
    cb.checked = s.enabled;
    cb.addEventListener("change", () => toggleSource(s, cb.checked));
    ul.append(h("li", { class: `src-item${s.enabled ? "" : " off"}` },
      cb,
      h("button", { type: "button", class: "src-open", onClick: () => openSource(s.id), title: t("sources.open", { title: s.title }) },
        h("span", { class: "src-id", text: s.id }),
        h("span", { class: "src-main" },
          h("span", { class: "src-title", text: s.title }),
          h("span", { class: "src-meta", text: `${kindLabel(s.kind)} · ${fmtChars(s.chars ?? s.text.length)}` }))),
      iconBtn("trash", t("sources.removeAria", { id: s.id }), () => removeSource(s), "danger-hover")));
  }
  wrap.append(ul, auxSection(nb));
  return wrap;
}

function readerView(src) {
  const wrap = h("div", { class: "reader" });
  wrap.append(h("div", { class: "reader-head" },
    btn(t("common.back"), { icon: "back", kind: "ghost", onClick: closeReader }),
    h("div", { class: "reader-title" }, h("span", { class: "src-id", text: src.id }), h("strong", { text: src.title }))));
  if (src.url) {
    wrap.append(h("div", { class: "reader-url" },
      h("span", { class: "reader-url-text", title: src.url, text: src.url.replace(/^https?:\/\/(www\.)?/i, "") }),
      btn(t("sources.url.open"), { icon: "external", kind: "ghost small", onClick: () => invoke("open_url", { url: src.url }).catch((e) => toast(String(e?.message || e), { error: true })) })));
  }
  const doc = h("article", { class: "reader-text", tabindex: "0", "aria-label": t("sources.readerText", { title: src.title }) });
  const parts = String(src.text).split(PAGE_SPLIT);
  if (parts[0].trim()) doc.append(h("div", { class: "page-text", text: parts[0].trim() }));
  for (let i = 1; i < parts.length; i += 2) {
    doc.append(h("div", { class: "page-marker", id: `pg-${parts[i]}`, "data-page": parts[i] }, h("span", { text: t("sources.page", { page: parts[i] }) })));
    if (parts[i + 1]?.trim()) doc.append(h("div", { class: "page-text", text: parts[i + 1].trim() }));
  }
  wrap.append(doc);
  return wrap;
}

export function openSource(id, page) {
  const nb = state.notebook;
  const src = nb?.sources.find((s) => s.id === id);
  if (!src) { toast(t("sources.notInNotebook", { id }), { error: true }); return; }
  if (window.innerWidth < 1300) emit("viewer:close");
  readerId = id;
  setCollapsed("src", false);
  setFlag("reader-open", true);
  render();
  const root = body();
  requestAnimationFrame(() => {
    const target = page && root.querySelector(`[data-page="${page}"]`);
    if (target) {
      target.scrollIntoView({ block: "start", behavior: matchMedia("(prefers-reduced-motion: reduce)").matches ? "auto" : "smooth" });
      target.classList.add("flash");
      setTimeout(() => target.classList.remove("flash"), 1800);
    } else {
      root.querySelector(".reader-text")?.scrollTo?.(0, 0);
      if (page) toast(t("sources.noPageMarker", { page, id }));
    }
  });
}

export function closeReader() {
  readerId = null;
  setFlag("reader-open", false);
  render();
}
