// Safe markdown (marked + DOMPurify) with the app's extras: citations, the study path and follow-up chips.
import { marked } from "../vendor/marked.esm.js";
import DOMPurify from "../vendor/purify.es.mjs";
import { svg } from "./icons.js";
import { t } from "./i18n.js";

marked.setOptions({ gfm: true, breaks: true });

const CITE_TEST = /\[F\d/;
const CITE_RE = /\[(F\d+)(?:\s*,\s*([^\]]*))?\]/g;
// "p. 3" in English answers, "pág. 3" in old Portuguese ones
const CITE_PAGE_RE = /p(?:ág)?\.?\s*(\d+)/i;

/**
 * `aux(blockText, index)` turns an ```aux block into an element (the chat's auxiliary materials card);
 * without it, or when it returns null, the block is removed.
 */
export function renderInto(el, md, { chips = false, aux = null } = {}) {
  const html = marked.parse(String(md || ""));
  el.innerHTML = DOMPurify.sanitize(html, { USE_PROFILES: { html: true } });
  enhance(el, { chips, aux });
  return el;
}

function enhance(root, { chips, aux }) {
  // external links don't work in the webview: they become plain text
  root.querySelectorAll("a").forEach((a) => {
    const s = document.createElement("span");
    s.className = "link-off";
    s.title = a.getAttribute("href") || "";
    s.append(...a.childNodes);
    a.replaceWith(s);
  });
  root.querySelectorAll("table").forEach((tbl) => {
    const w = document.createElement("div");
    w.className = "tbl";
    tbl.replaceWith(w);
    w.append(tbl);
  });
  // ```path (and the legacy ```trilha) becomes a checklist
  root.querySelectorAll("pre > code.language-path, pre > code.language-trilha").forEach((code) => {
    code.closest("pre").replaceWith(buildPath(code.textContent));
  });
  root.querySelectorAll("pre > code.language-aux").forEach((code, i) => {
    const pre = code.closest("pre");
    const card = aux ? aux(code.textContent, i) : null;
    if (card) pre.replaceWith(card); else pre.remove();
  });
  buildFollowups(root, chips);
  if (chips) buildLegacyContinue(root);
  citeText(root);
}

function citeText(root) {
  const walker = document.createTreeWalker(root, NodeFilter.SHOW_TEXT, {
    acceptNode: (n) => (n.parentElement.closest("pre,code,button,.path") || !CITE_TEST.test(n.nodeValue) ? NodeFilter.FILTER_REJECT : NodeFilter.FILTER_ACCEPT),
  });
  const nodes = [];
  while (walker.nextNode()) nodes.push(walker.currentNode);
  for (const node of nodes) {
    const text = node.nodeValue;
    const frag = document.createDocumentFragment();
    let last = 0;
    CITE_RE.lastIndex = 0;
    for (const m of text.matchAll(CITE_RE)) {
      frag.append(text.slice(last, m.index));
      const page = CITE_PAGE_RE.exec(m[2] || "");
      const b = document.createElement("button");
      b.type = "button";
      b.className = "cite";
      b.dataset.src = m[1];
      if (page) b.dataset.page = page[1];
      b.textContent = m[0];
      b.title = page ? t("cite.openPage", { id: m[1], page: page[1] }) : t("cite.open", { id: m[1] });
      frag.append(b);
      last = m.index + m[0].length;
    }
    frag.append(text.slice(last));
    node.replaceWith(frag);
  }
  CITE_RE.lastIndex = 0;
}

/** A ```path block becomes a visual checklist with progress. */
export function buildPath(src) {
  const items = src.split("\n").map((l) => /^\s*\[( |x|X)\]\s*(.+)$/.exec(l)).filter(Boolean)
    .map((m) => ({ done: m[1].toLowerCase() === "x", text: m[2].trim() }));
  const box = document.createElement("div");
  box.className = "path";
  if (!items.length) { box.textContent = src; return box; }
  const done = items.filter((i) => i.done).length;
  const current = items.findIndex((i) => !i.done);

  const head = document.createElement("div");
  head.className = "path-head";
  const title = document.createElement("strong");
  title.textContent = t("path.title");
  const progress = document.createElement("span");
  progress.textContent = t("path.progress", { done, total: items.length });
  head.append(title, progress);
  const bar = document.createElement("div");
  bar.className = "path-bar";
  bar.setAttribute("aria-hidden", "true");
  const fill = document.createElement("i");
  fill.style.width = `${(done / items.length) * 100}%`;
  bar.append(fill);
  box.append(head, bar);

  const ol = document.createElement("ol");
  items.forEach((it, i) => {
    const li = document.createElement("li");
    li.className = it.done ? "done" : i === current ? "current" : "";
    const mark = document.createElement("span");
    mark.className = "path-box";
    mark.innerHTML = it.done ? svg("check", 14) : "";
    const label = document.createElement("span");
    label.className = "path-txt";
    label.textContent = it.text.replace(/^\d+[.)]\s*/, "");
    const sr = document.createElement("span");
    sr.className = "sr";
    sr.textContent = ` (${t(it.done ? "path.done" : i === current ? "path.current" : "path.pending")})`;
    li.append(mark, label, sr);
    ol.append(li);
  });
  box.append(ol);
  return box;
}

function chipButton(question) {
  const b = document.createElement("button");
  b.type = "button";
  b.className = "chip";
  b.dataset.q = question;
  b.textContent = question;
  return b;
}

/**
 * A ```followups block (one question per line) becomes clickable chips. While the answer is
 * still streaming (chips off) the block is hidden, so it doesn't flash as a code block.
 */
function buildFollowups(root, chips) {
  root.querySelectorAll("pre > code.language-followups").forEach((code) => {
    const pre = code.closest("pre");
    const questions = code.textContent.split("\n").map((l) => l.trim().replace(/^(?:[-*•]|\d+[.)])\s*/, "")).filter(Boolean);
    if (!chips || !questions.length) { pre.remove(); return; }
    const wrap = document.createElement("div");
    wrap.className = "chips continue";
    questions.forEach((q) => wrap.append(chipButton(q)));
    pre.replaceWith(wrap);
  });
}

/** Legacy: "**Para continuar:**" followed by a list (old chats) becomes chips too. */
function buildLegacyContinue(root) {
  for (const strong of root.querySelectorAll("strong")) {
    if (!/^para continuar/i.test(strong.textContent.trim())) continue;
    const p = strong.closest("p");
    const list = p?.nextElementSibling;
    if (!list || !/^(UL|OL)$/.test(list.tagName)) continue;
    const wrap = document.createElement("div");
    wrap.className = "chips continue";
    for (const li of list.querySelectorAll(":scope > li")) {
      const q = li.textContent.trim().replace(/^[-*]\s*/, "");
      if (q) wrap.append(chipButton(q));
    }
    p.classList.add("continue-label");
    list.replaceWith(wrap);
  }
}

export function stripFence(text) {
  const m = /^```(?:markdown|md)?\s*\n([\s\S]*?)\n```\s*$/i.exec(text.trim());
  return m ? m[1] : text.trim();
}
