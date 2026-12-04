// Studio panel: generation items, saved notes and the viewer that replaces the panel.
import { ask } from "./api.js";
import { state, emit, on, save } from "./store.js";
import { h, btn, iconBtn, toast, shortDate, uid, relDate } from "./util.js";
import { setFlag, hasFlag, makeRoomForViewer } from "./layout.js";
import { stripFence } from "./markdown.js";
import { hasActive } from "./overview.js";
import { STUDIO, buildSourcesBlock, studioSystem, studioLabel, studioDesc, studioPrompt } from "./prompts.js";
import { parseJsonFromText, todayISO } from "./practice.js";
import { renderMarkdownViewer } from "./viewers/markdown.js";
import { renderFlashcards } from "./viewers/flashcards.js";
import { renderQuiz } from "./viewers/quiz.js";
import { renderMindmap } from "./viewers/mindmap.js";
import { svg } from "./icons.js";
import { t } from "./i18n.js";

const body = () => document.getElementById("studio-body");
const jobs = new Map(); // kind -> true while generating
const errors = new Map(); // kind -> message
const drafts = new Map(); // kind -> text typed in "Customize"
let selected = null;
let viewerId = null;
let cleanup = null;

const ITEM = Object.fromEntries(STUDIO.map((s) => [s.kind, s]));

/** "Generate study guide", but acronyms such as FAQ keep their capitals. */
const lower = (s) => (s === s.toUpperCase() ? s : s.toLowerCase());

export function initStudio() {
  on("notebook:open", () => { selected = null; viewerId = null; errors.clear(); renderStudio(); });
  on("notebook:close", () => closeViewer(true));
  on("sources", () => { if (!viewerId) renderStudio(); });
  on("notes", () => { if (!viewerId) renderStudio(); });
  on("studio:generate", ({ kind, opts }) => generate(kind, opts));
  on("viewer:close", () => closeViewer());
}

function renderStudio() {
  if (!state.notebook) return;
  if (viewerId && state.notebook.notes.some((n) => n.id === viewerId)) return renderViewer();
  viewerId = null;
  renderMain();
}

// ---------- main screen ----------
function renderMain() {
  const nb = state.notebook;
  const root = body();
  root.replaceChildren();
  const enabled = hasActive(nb);
  if (!enabled) root.append(h("p", { class: "hint", text: t("studio.needSources") }));

  const grid = h("div", { class: "studio-grid" });
  STUDIO.forEach((item, i) => {
    const busy = jobs.has(item.kind);
    const label = studioLabel(item.kind);
    const b = h("button", {
      type: "button", class: `studio-item${selected === item.kind ? " sel" : ""}${busy ? " busy" : ""}`,
      disabled: !enabled || busy, "aria-pressed": String(selected === item.kind),
      title: enabled ? studioDesc(item.kind) : t("studio.needSourcesTitle"),
      onClick: () => { selected = selected === item.kind ? null : item.kind; renderMain(); },
    },
      h("span", { class: "si-icon", html: svg(item.icon, 24) }),
      h("span", { class: "si-label", text: busy ? t("studio.generating") : label }),
      h("span", { class: "si-desc", text: busy ? label : studioDesc(item.kind) }),
      busy ? h("span", { class: "spinner", "aria-hidden": "true" }) : null);
    grid.append(b);
    // the form goes right after the row of the selected item
    const endOfRow = i % 2 === 1 || i === STUDIO.length - 1;
    const rowHasSel = selected && STUDIO.slice(i - (i % 2), i + 1).some((s) => s.kind === selected);
    if (endOfRow && rowHasSel && enabled) grid.append(formBlock(ITEM[selected]));
  });
  // errors from generations that already finished
  root.append(grid);
  for (const [kind, msg] of errors) {
    if (kind === selected) continue;
    root.append(h("p", { class: "gen-error", role: "alert" }, h("strong", { text: `${studioLabel(kind)}: ` }), msg));
  }

  root.append(h("h3", { class: "notes-title", text: t("studio.savedNotes") }));
  if (!nb.notes.length) {
    root.append(h("p", { class: "empty-note", text: t("studio.emptyNotes") }));
  } else {
    root.append(h("ul", { class: "notes" }, nb.notes.map(noteRow)));
  }
}

function formBlock(item) {
  const kind = item.kind;
  const ta = h("textarea", { rows: "2", id: "studio-opts", placeholder: t("studio.optionsPlaceholder") });
  ta.value = drafts.get(kind) || "";
  ta.addEventListener("input", () => drafts.set(kind, ta.value));
  const form = h("form", { class: "studio-form", onSubmit: (e) => { e.preventDefault(); generate(kind, ta.value); } },
    h("label", { for: "studio-opts", text: t("studio.customize") }),
    ta,
    errors.has(kind) ? h("p", { class: "gen-error", role: "alert", text: errors.get(kind) }) : null,
    h("div", { class: "studio-form-actions" },
      btn(t("studio.generate", { name: lower(studioLabel(kind)) }), { kind: "primary", type: "submit" }),
      btn(t("common.cancel"), { kind: "ghost", onClick: () => { selected = null; renderMain(); } })));
  return form;
}

function noteRow(n) {
  const item = ITEM[n.kind];
  const count = n.data?.cards ? t("studio.cardsCount", { count: n.data.cards.length })
    : n.data?.questions ? t("studio.questionsCount", { count: n.data.questions.length }) : "";
  return h("li", { class: "note" },
    h("button", { type: "button", class: "note-open", onClick: () => openNote(n.id) },
      h("span", { class: "note-ico", html: svg(item?.icon || "note", 20) }),
      h("span", { class: "note-main" },
        h("span", { class: "note-title", text: n.title }),
        h("span", { class: "note-meta", text: [count, relDate(n.createdAt)].filter(Boolean).join(" · ") }))),
    iconBtn("trash", t("studio.removeNote", { title: n.title }), () => removeNote(n), "danger-hover"));
}

function removeNote(n) {
  const nb = state.notebook;
  const idx = nb.notes.indexOf(n);
  if (idx < 0) return;
  nb.notes.splice(idx, 1);
  save();
  emit("notes");
  toast(t("studio.noteRemoved"), { action: { label: t("studio.undo"), onClick: () => { nb.notes.splice(Math.min(idx, nb.notes.length), 0, n); save(nb); emit("notes"); } } });
}

// ---------- generation ----------
/** Turns the AI's raw answer into a note in the v2 data model. Throws when the format is wrong. */
function buildNote(item, raw) {
  const note = { id: uid("n"), kind: item.kind, title: `${studioLabel(item.kind)} · ${shortDate()}`, createdAt: new Date().toISOString() };
  const bad = () => { throw new Error(t("studio.badFormat")); };
  if (item.output === "markdown") {
    note.content = stripFence(raw);
    if (!note.content) bad();
    return note;
  }
  let obj;
  try { obj = parseJsonFromText(raw); } catch { bad(); }
  const general = t("studio.defaultTopic");
  if (item.kind === "flashcards") {
    const list = Array.isArray(obj) ? obj : obj.cards;
    const cards = (list || []).filter((c) => c && c.front && c.back).map((c, i) => ({
      id: `c${i + 1}`, front: String(c.front), back: String(c.back), source: String(c.source || ""), topic: String(c.topic || general),
      box: 1, due: todayISO(), rightCount: 0, wrongCount: 0,
    }));
    if (!cards.length) bad();
    note.data = { cards };
  } else if (item.kind === "quiz") {
    const questions = (obj.questions || []).filter((q) => q && q.question && Array.isArray(q.options) && q.options.length === 4 && Number.isInteger(q.answer) && q.answer >= 0 && q.answer < 4)
      .map((q) => ({ ...q, topic: q.topic || general, hint: q.hint || "", explanation: q.explanation || "", source: q.source || "",
        whyWrong: Array.isArray(q.whyWrong) && q.whyWrong.length === 4 ? q.whyWrong : ["", "", "", ""] }));
    if (!questions.length) bad();
    note.data = { questions, attempts: [] };
  } else if (item.kind === "mindmap") {
    if (!obj?.root?.title) bad();
    note.data = { root: obj.root };
  }
  return note;
}

async function generate(kind, opts = "") {
  const item = ITEM[kind];
  const nb = state.notebook;
  if (!item || jobs.has(kind) || !hasActive(nb)) return;
  jobs.set(kind, true);
  errors.delete(kind);
  if (!viewerId) renderMain();
  try {
    const { block } = buildSourcesBlock(nb.sources);
    const raw = await ask({ system: studioSystem(block), messages: [{ role: "user", content: studioPrompt(item, opts) }] });
    const note = buildNote(item, raw);
    nb.notes.unshift(note);
    drafts.delete(kind);
    if (selected === kind) selected = null;
    save(nb);
    if (nb === state.notebook) { emit("notes"); openNote(note.id); }
  } catch (e) {
    errors.set(kind, e.message);
    if (nb === state.notebook && !viewerId) renderMain();
    else toast(`${studioLabel(kind)}: ${e.message}`, { error: true });
  } finally {
    jobs.delete(kind);
    if (nb === state.notebook && !viewerId) renderMain();
  }
}

// ---------- viewer ----------
export function openNote(id) {
  viewerId = id;
  setFlag("viewer-open", true);
  makeRoomForViewer();
  renderViewer();
}

function closeViewer(silent) {
  cleanup?.();
  cleanup = null;
  viewerId = null;
  setFlag("viewer-open", false);
  setFlag("viewer-full", false);
  if (!silent) renderMain();
}

function renderViewer() {
  cleanup?.();
  cleanup = null;
  const nb = state.notebook;
  const note = nb.notes.find((n) => n.id === viewerId);
  const root = body();
  root.replaceChildren();
  const full = hasFlag("viewer-full");
  const fullLabel = t(full ? "studio.exitFullscreen" : "studio.fullscreen");
  const head = h("div", { class: "viewer-head" },
    btn(t("common.back"), { icon: "back", kind: "ghost", onClick: () => closeViewer() }),
    h("h3", { class: "viewer-title", text: note.title }),
    btn(fullLabel, { icon: full ? "shrink" : "expand", kind: "ghost", aria: fullLabel, onClick: () => { setFlag("viewer-full", !full); renderViewer(); } }));
  const host = h("div", { class: `viewer-body kind-${note.kind}` });
  root.append(head, host);
  const ctx = { notebook: nb, note, save: () => save(nb) };
  const fn = note.kind === "flashcards" && note.data?.cards ? renderFlashcards
    : note.kind === "quiz" && note.data?.questions ? renderQuiz
    : note.kind === "mindmap" && note.data?.root ? renderMindmap
    : renderMarkdownViewer;
  cleanup = fn(host, ctx) || null;
  host.scrollTop = 0;
}
