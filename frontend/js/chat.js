// Central chat: Notebook / Guided study modes, streaming, overview, citations and chips.
import { ask } from "./api.js";
import { state, emit, on, save } from "./store.js";
import { h, btn, toast, confirmDialog, fmtChars, shortDate, uid } from "./util.js";
import { svg } from "./icons.js";
import { renderInto } from "./markdown.js";
import { setFlag } from "./layout.js";
import { job as ovJob, generateOverview, sourcesSig, hasActive, cancelOverview } from "./overview.js";
import { buildSourcesBlock, notebookSystem, guidedSystem, MAX_SOURCE_CHARS } from "./prompts.js";
import { t } from "./i18n.js";
import { ingestAnswer, renderAuxInline, stripAux } from "./materials.js";

// Quick commands of Guided study; the texts are chat.quick.<id>
const QUICK = ["easier", "anotherExample", "quizMe", "summarize", "justAnswer"];
const $ = (id) => document.getElementById(id);
let mode = "notebook"; // "notebook" | "guided"
let pending = null; // {mode, nb, text, el, req}
let errorState = null; // {mode, message}
let raf = 0;

export function initChat() {
  const form = $("composer");
  const input = $("input");
  $("btn-send").innerHTML = svg("send", 18);
  form.addEventListener("submit", (e) => { e.preventDefault(); if (pending) pending.req?.cancel(); else submit(); });
  input.addEventListener("keydown", (e) => {
    if (e.key === "Enter" && !e.shiftKey && !e.isComposing) { e.preventDefault(); if (!pending) submit(); }
  });
  input.addEventListener("input", autoGrow);
  document.querySelectorAll(".seg [data-mode]").forEach((b) => b.addEventListener("click", () => setMode(b.dataset.mode)));
  $("btn-clear").addEventListener("click", clearChat);

  on("notebook:open", () => { mode = "notebook"; pending = null; errorState = null; input.value = ""; autoGrow(); syncTabs(); renderChat(); });
  on("notebook:closing", () => { pending?.req?.cancel(); cancelOverview(); });
  on("sources", () => { renderChat(false); });
  on("overview", () => renderChat(false));
  on("aux", () => renderChat(false));
  on("sources:added", () => {
    const nb = state.notebook;
    if (nb.overview?.summary) return; // already there: the student refreshes it with the button
    generateOverview(nb);
  });
  on("chat:send", ({ mode: m, text }) => {
    setFlag("viewer-full", false);
    if (pending) { toast(t("chat.busyWait")); return; }
    if (m && m !== mode) setMode(m);
    send(text);
  });
  document.addEventListener("keydown", (e) => {
    if ((e.ctrlKey || e.metaKey) && e.key.toLowerCase() === "k" && state.notebook) { e.preventDefault(); input.focus(); }
  });
}

function autoGrow() {
  const i = $("input");
  if (!i.offsetParent) return; // hidden: scrollHeight would be 0 and cut the text
  i.style.height = "auto";
  i.style.height = `${Math.max(38, Math.min(i.scrollHeight, 180))}px`;
}

function syncTabs() {
  document.querySelectorAll(".seg [data-mode]").forEach((b) => b.setAttribute("aria-selected", String(b.dataset.mode === mode)));
}
function setMode(m) {
  if (m === mode) return;
  mode = m;
  syncTabs();
  renderChat();
}

async function clearChat() {
  const nb = state.notebook;
  if (!nb.chats[mode].length) return;
  if (pending) { toast(t("chat.stopFirst")); return; }
  const ok = await confirmDialog({
    title: t("chat.clearConfirm.title"),
    message: t("chat.clearConfirm.message", { mode: t(`chat.mode.${mode}`) }),
    confirmLabel: t("chat.clearConfirm.confirm"), danger: true,
  });
  if (!ok) return;
  nb.chats[mode] = [];
  errorState = null;
  save();
  renderChat();
}

// ---------- sending ----------
function submit() {
  const input = $("input");
  const text = input.value.trim();
  if (!text) return;
  input.value = "";
  autoGrow();
  send(text);
}

function send(text) {
  const nb = state.notebook;
  if (pending || !text) return;
  if (mode === "notebook" && !hasActive(nb)) { toast(t("chat.needSource")); return; }
  nb.chats[mode].push({ role: "user", content: text });
  save();
  errorState = null;
  run();
}

async function run() {
  const nb = state.notebook;
  const m = mode;
  const { block } = buildSourcesBlock(nb.sources);
  const system = m === "guided" ? guidedSystem(block, hasActive(nb), nb.aux) : notebookSystem(block, nb.aux);
  const messages = nb.chats[m].slice(-30).map(({ role, content }) => ({ role, content }));
  while (messages.length && messages[0].role !== "user") messages.shift();

  pending = { mode: m, nb, text: "", el: null, statusEl: null, searching: "", req: null };
  errorState = null;
  renderChat();
  setBusy(true);
  const req = ask({
    system, messages, webSearch: true,
    onChunk: (_, full) => { pending.text = full; pending.searching = ""; scheduleStream(); },
    onTool: ({ query }) => { pending.searching = query || "…"; showSearching(); },
  });
  pending.req = req;
  try {
    const text = await req;
    const msg = { role: "assistant", content: text };
    const added = ingestAnswer(nb, text);
    if (added.length) msg.aux = added.map((a) => a.id);
    nb.chats[m].push(msg);
    save(nb);
  } catch (e) {
    if (e.name === "Cancelled") {
      if (e.partial?.trim()) { nb.chats[m].push({ role: "assistant", content: e.partial }); save(nb); }
    } else if (nb === state.notebook) {
      errorState = { mode: m, message: e.message };
    }
  } finally {
    pending = null;
    setBusy(false);
    if (nb === state.notebook) renderChat();
  }
}

/** "Searching the web: …" under the answer while the AI waits for a search. */
function showSearching() {
  const el = pending?.statusEl;
  if (!el) return;
  el.hidden = !pending.searching;
  el.lastChild.textContent = pending.searching ? t("chat.searching", { query: pending.searching }) : "";
  if (nearBottom()) scrollToBottom();
}

function scheduleStream() {
  if (raf) return;
  raf = requestAnimationFrame(() => {
    raf = 0;
    if (!pending?.el) return;
    const stick = nearBottom();
    renderInto(pending.el, pending.text, { chips: false });
    showSearching();
    if (stick) scrollToBottom();
  });
}

function setBusy(busy) {
  const b = $("btn-send");
  b.innerHTML = svg(busy ? "stop" : "send", 18);
  b.setAttribute("aria-label", busy ? t("chat.stop") : t("chat.send"));
  b.title = busy ? t("chat.stop") : t("chat.send");
  b.classList.toggle("stop", busy);
}

// ---------- rendering ----------
const scroller = () => $("chat-scroll");
const nearBottom = () => { const s = scroller(); return s.scrollHeight - s.scrollTop - s.clientHeight < 140; };
const scrollToBottom = () => { const s = scroller(); s.scrollTop = s.scrollHeight; };

function renderChat(keepScroll = true) {
  const nb = state.notebook;
  if (!nb) return;
  const col = $("chat-col");
  const s = scroller();
  const prevTop = s.scrollTop;
  const stick = nearBottom() || !!pending;
  col.replaceChildren();

  const msgs = nb.chats[mode];
  if (mode === "notebook") col.append(...headBlock(nb));
  else if (!msgs.length && !pending) col.append(guidedIntro(nb));

  msgs.forEach((m, i) => col.append(m.role === "user" ? userMsg(m, i) : assistantMsg(m, msgs[i - 1], i)));

  if (pending && pending.mode === mode) {
    const el = h("div", { class: "md prose" });
    pending.el = el;
    if (pending.text) renderInto(el, pending.text);
    else el.append(h("span", { class: "typing", role: "status", "aria-label": t("chat.typing") }, h("i"), h("i"), h("i")));
    const status = h("p", { class: "searching", role: "status", hidden: true }, h("span", { "aria-hidden": "true", html: svg("search", 15) }), h("span"));
    pending.statusEl = status;
    col.append(h("article", { class: "msg assistant live" }, el, status));
    showSearching();
  }
  if (errorState && errorState.mode === mode) col.append(errorMsg(errorState.message));

  $("btn-clear").hidden = !msgs.length;
  renderComposerState(nb);
  if (stick && (pending || keepScroll === true)) scrollToBottom(); else s.scrollTop = prevTop;
}

function userMsg(m, i) {
  const actions = h("div", { class: "msg-actions" },
    iconAction("copy", t("common.copy"), () => copyText(m.content)),
    iconAction("edit", t("chat.actions.edit"), () => editMsg(i)),
    iconAction("refresh", t("chat.actions.resend"), () => resendFrom(i)),
    iconAction("trash", t("chat.actions.delete"), () => deleteMsg(i), "danger-hover"));
  return h("article", { class: "msg user", "data-index": String(i) }, h("div", { class: "bubble", text: m.content }), actions);
}

function assistantMsg(m, prev, i) {
  const md = h("div", { class: "md prose" });
  renderInto(md, m.content, { chips: true, aux: (_, k) => (k === 0 ? renderAuxInline(m.aux) : null) });
  const actions = h("div", { class: "msg-actions" },
    btn(t("common.copy"), { icon: "copy", kind: "ghost small", onClick: () => copyText(stripAux(m.content)) }),
    btn(t("chat.saveNote"), { icon: "note", kind: "ghost small", onClick: () => saveAsNote(m, prev) }),
    iconAction("refresh", t("chat.actions.regenerate"), () => regenerate(i)),
    iconAction("trash", t("chat.actions.delete"), () => deleteMsg(i), "danger-hover"));
  return h("article", { class: "msg assistant" }, md, actions);
}

/** A small icon button with a tooltip, for the row under each message. */
function iconAction(icon, label, onClick, cls = "") {
  const b = h("button", { type: "button", class: `icon-btn msg-act ${cls}`.trim(), title: label, "aria-label": label, html: svg(icon, 16) });
  b.addEventListener("click", onClick);
  return b;
}

async function copyText(text) {
  try { await navigator.clipboard.writeText(text); toast(t("common.copied")); } catch { toast(t("common.copyFailed"), { error: true }); }
}

// ---------- message actions ----------
/** Refuses while an answer is being written: the conversation can't change under it. */
function busy() {
  if (!pending) return false;
  toast(t("chat.busyChange"));
  return true;
}

/** Asks before dropping the `count` messages that come after the one acted on. */
async function confirmDiscard(count) {
  if (count <= 0) return true;
  return confirmDialog({
    title: t("chat.discard.title"),
    message: t("chat.discard.message", { count }),
    confirmLabel: t("chat.discard.confirm"),
    danger: true,
  });
}

function deleteMsg(i) {
  if (busy()) return;
  const nb = state.notebook;
  const list = nb.chats[mode];
  const [removed] = list.splice(i, 1);
  if (!removed) return;
  errorState = null;
  save();
  renderChat(false);
  const m = mode;
  toast(t("chat.deleted"), { action: { label: t("studio.undo"), onClick: () => {
    nb.chats[m].splice(Math.min(i, nb.chats[m].length), 0, removed);
    save(nb);
    if (nb === state.notebook) renderChat(false);
  } } });
}

/** Sends a user message again: what came after it is replaced by a new answer. */
async function resendFrom(i) {
  if (busy()) return;
  const list = state.notebook.chats[mode];
  const msg = list[i];
  if (!(await confirmDiscard(list.length - i - 1)) || pending) return;
  const at = list.indexOf(msg); // the list may have changed while the dialog was open
  if (at < 0) return;
  list.splice(at + 1);
  save();
  run();
}

/** A new answer in place of this one (and of what came after it). */
async function regenerate(i) {
  if (busy()) return;
  const list = state.notebook.chats[mode];
  let u = i - 1;
  while (u >= 0 && list[u].role !== "user") u--;
  if (u < 0) { toast(t("chat.actions.noQuestion")); return; }
  const question = list[u];
  if (!(await confirmDiscard(list.length - i - 1)) || pending) return;
  const at = list.indexOf(question);
  if (at < 0) return;
  list.splice(at + 1);
  save();
  run();
}

/** Edits a user message in place; saving sends it again and replaces what came after it. */
function editMsg(i) {
  if (busy()) return;
  const list = state.notebook.chats[mode];
  const art = $("chat-col").querySelector(`.msg.user[data-index="${i}"]`);
  if (!art || !list[i]) return;
  const area = h("textarea", { class: "edit-area", rows: "3", "aria-label": t("chat.actions.edit") });
  area.value = list[i].content;
  const later = list.length - i - 1;
  const saveEdit = () => {
    const text = area.value.trim();
    if (!text || pending) return;
    list[i].content = text;
    list.splice(i + 1);
    save();
    run();
  };
  const box = h("div", { class: "edit-box" }, area,
    later ? h("p", { class: "hint", text: t("chat.actions.editHint", { count: later }) }) : null,
    h("div", { class: "row" },
      btn(t("common.cancel"), { kind: "ghost small", onClick: () => renderChat(false) }),
      btn(t("chat.actions.saveSend"), { kind: "primary small", onClick: saveEdit })));
  area.addEventListener("keydown", (e) => {
    if (e.key === "Enter" && !e.shiftKey && !e.isComposing) { e.preventDefault(); saveEdit(); }
    if (e.key === "Escape") { e.preventDefault(); renderChat(false); }
  });
  art.replaceChildren(box);
  area.focus();
  area.setSelectionRange(area.value.length, area.value.length);
  area.style.height = `${Math.min(area.scrollHeight + 4, 260)}px`;
}

function saveAsNote(m, prev) {
  const nb = state.notebook;
  const q = prev?.role === "user" ? prev.content.replace(/\s+/g, " ").slice(0, 48) : "";
  nb.notes.unshift({ id: uid("n"), kind: "note", title: t("chat.noteTitle", { text: q || shortDate() }), createdAt: new Date().toISOString(), content: stripAux(m.content) });
  save();
  emit("notes");
  toast(t("chat.noteSaved"));
}

function errorMsg(message) {
  return h("article", { class: "msg error", role: "alert" },
    h("p", { class: "error-title", text: t("chat.error.title") }),
    h("p", { class: "error-text", text: message }),
    btn(t("chat.error.retry"), { icon: "refresh", onClick: () => { if (!pending) run(); } }));
}

function headBlock(nb) {
  if (!hasActive(nb)) {
    const hasSources = nb.sources.length > 0;
    return [h("div", { class: "empty" },
      h("p", { class: "empty-title", text: t(hasSources ? "chat.empty.inactive.title" : "chat.empty.blank.title") }),
      h("p", { text: t(hasSources ? "chat.empty.inactive.text" : "chat.empty.blank.text") }))];
  }
  return [overviewCard(nb)];
}

function overviewCard(nb) {
  const card = h("section", { class: "overview", "aria-label": t("overview.title") });
  const ov = nb.overview;
  const stale = ov && ov.sig !== sourcesSig(nb);
  card.append(h("h2", { class: "ov-title", text: t("overview.title") }));
  if (ovJob.loading && ovJob.nb === nb) {
    card.append(h("p", { class: "ov-loading", role: "status" }, h("span", { class: "spinner", "aria-hidden": "true" }), t("overview.loading")));
    return card;
  }
  if (ovJob.error && ovJob.nb === nb && !ov) {
    card.append(h("p", { class: "error-text", text: ovJob.error }), btn(t("chat.error.retry"), { icon: "refresh", onClick: () => generateOverview(nb) }));
    return card;
  }
  if (!ov) {
    card.append(h("p", { text: t("overview.empty") }),
      btn(t("overview.generate"), { kind: "primary", onClick: () => generateOverview(nb) }));
    return card;
  }
  const summary = h("div", { class: "md prose ov-summary" });
  renderInto(summary, ov.summary);
  card.append(summary);
  if (ov.topics?.length) card.append(h("ul", { class: "topics", "aria-label": t("overview.topics") }, ov.topics.map((topic) => h("li", { class: "topic", text: topic }))));
  if (ov.questions?.length) {
    card.append(h("p", { class: "ov-sub", text: t("overview.questions") }),
      h("div", { class: "suggestions" }, ov.questions.map((q) => h("button", { type: "button", class: "chip suggestion", text: q, onClick: () => { if (!pending) send(q); } }))));
  }
  card.append(h("div", { class: "ov-foot" },
    stale ? h("span", { class: "stale", text: t("overview.stale") }) : null,
    btn(t("overview.refresh"), { icon: "refresh", kind: `ghost small${stale ? " attn" : ""}`, onClick: () => generateOverview(nb) }),
    ovJob.error && ovJob.nb === nb ? h("span", { class: "error-text", text: ovJob.error }) : null));
  return card;
}

function guidedIntro(nb) {
  const topics = nb.overview?.topics?.slice(0, 4) || [];
  const box = h("div", { class: "empty guided-intro" },
    h("p", { class: "empty-title", text: t("guided.title") }),
    h("p", { text: t(hasActive(nb) ? "guided.introWithSources" : "guided.introNoSources") }));
  const starts = topics.map((topic) => t("guided.startTopic", { topic }));
  if (!starts.length) starts.push(t("guided.startNew"));
  box.append(h("div", { class: "chips" }, starts.map((s) => h("button", { type: "button", class: "chip", text: s, onClick: () => { if (!pending) send(s); } }))));
  return box;
}

function renderComposerState(nb) {
  const input = $("input");
  const blocked = mode === "notebook" && !hasActive(nb);
  input.disabled = blocked;
  input.placeholder = t(blocked ? "chat.placeholder.blocked" : mode === "notebook" ? "chat.placeholder.notebook" : "chat.placeholder.guided");
  $("btn-send").disabled = blocked;

  const quick = $("quick");
  quick.hidden = mode !== "guided";
  if (mode === "guided" && !quick.children.length) {
    QUICK.forEach((id) => {
      const text = t(`chat.quick.${id}`);
      quick.append(h("button", { type: "button", class: "chip", text, "aria-label": t("chat.quick.aria", { text }), onClick: () => { if (!pending) send(text); } }));
    });
  }

  const { chars, count, truncated } = buildSourcesBlock(nb.sources);
  const foot = $("chat-foot");
  foot.replaceChildren(t("chat.foot", { sources: t("sources.active", { count }), chars: fmtChars(chars, true) }));
  if (truncated) foot.append(" ", h("span", { class: "warn", text: t("chat.truncated", { size: fmtChars(MAX_SOURCE_CHARS) }) }));
}
