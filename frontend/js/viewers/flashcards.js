// Flashcards: ruled index cards with a 3D flip, Leitner boxes, "Explain" and Anki export.
import { invoke, ask } from "../api.js";
import { h, btn, toast, bindKeys } from "../util.js";
import { renderInto } from "../markdown.js";
import { buildSourcesBlock, studioSystem, explainCardPrompt } from "../prompts.js";
import { leitnerUpdate, isDue, toAnki, todayISO } from "../practice.js";
import { t } from "../i18n.js";

export function renderFlashcards(host, ctx) {
  const { note, notebook } = ctx;
  const cards = note.data.cards;
  const byId = (id) => cards.find((c) => c.id === id);
  const due = () => cards.filter((c) => isDue(c));

  let mode = due().length ? "due" : "all";
  let queue = [], idx = 0, flipped = false, answered = null, stats = { right: 0, wrong: 0 }, explainReq = null, finished = false;

  function start(m) {
    explainReq?.cancel();
    mode = m;
    queue = (m === "due" ? due() : cards).map((c) => c.id);
    idx = 0; flipped = false; answered = null; stats = { right: 0, wrong: 0 }; finished = false;
    draw();
  }

  function flip(force) {
    if (finished || !queue.length) return;
    flipped = force ?? !flipped;
    const f = host.querySelector(".flashcard");
    f?.classList.toggle("flipped", flipped);
    f?.setAttribute("aria-pressed", String(flipped));
    host.querySelectorAll(".answer-btn").forEach((b) => (b.disabled = !flipped || !!answered));
  }

  function answer(right) {
    if (!flipped || answered || finished) return;
    const id = queue[idx];
    const i = cards.findIndex((c) => c.id === id);
    cards[i] = leitnerUpdate(cards[i], right);
    ctx.save();
    right ? stats.right++ : stats.wrong++;
    answered = right ? "right" : "wrong";
    if (right) next(); else draw();
  }

  function next() {
    explainReq?.cancel();
    idx++; flipped = false; answered = null;
    if (idx >= queue.length) finished = true;
    draw();
  }

  async function explain(card, out, button) {
    button.disabled = true;
    out.classList.add("on");
    out.replaceChildren(h("span", { class: "typing", role: "status", "aria-label": t("flashcards.explaining") }, h("i"), h("i"), h("i")));
    let raf = 0, txt = "";
    try {
      const { block } = buildSourcesBlock(notebook.sources);
      explainReq = ask({ system: studioSystem(block), messages: [{ role: "user", content: explainCardPrompt(card) }],
        onChunk: (_, full) => { txt = full; if (!raf) raf = requestAnimationFrame(() => { raf = 0; renderInto(out, txt); }); } });
      renderInto(out, await explainReq);
    } catch (e) {
      if (e.name !== "Cancelled") { out.replaceChildren(h("p", { class: "error-text", text: e.message })); button.disabled = false; }
    }
  }

  async function exportAnki() {
    try {
      const path = await invoke("save_text_file", { defaultName: "flashcards.txt", content: toAnki(cards, notebook.title, t("flashcards.ankiTag")) });
      if (path) toast(t("flashcards.exported", { path }));
    } catch (e) { toast(String(e), { error: true }); }
  }

  function nextReviewText() {
    const next = cards.map((c) => c.due).filter(Boolean).sort()[0];
    if (!next) return "";
    const days = Math.round((Date.parse(next) - Date.parse(todayISO())) / 864e5);
    if (days <= 0) return t("flashcards.nextToday");
    return days === 1 ? t("flashcards.nextTomorrow") : t("flashcards.nextDays", { count: days });
  }

  function draw() {
    host.replaceChildren();
    const seg = h("div", { class: "seg small", role: "group", "aria-label": t("flashcards.which") },
      h("button", { type: "button", "aria-pressed": String(mode === "due"), text: t("flashcards.reviewDue", { count: due().length }), onClick: () => start("due") }),
      h("button", { type: "button", "aria-pressed": String(mode === "all"), text: t("flashcards.all", { count: cards.length }), onClick: () => start("all") }));
    host.append(h("div", { class: "fc-top" }, seg));

    if (!queue.length) {
      host.append(h("div", { class: "fc-done" },
        h("p", { class: "empty-title", text: mode === "due" ? t("flashcards.nothingDue") : t("flashcards.noCards") }),
        h("p", { text: nextReviewText() }),
        mode === "due" ? btn(t("flashcards.reviewAll"), { kind: "primary", onClick: () => start("all") }) : null));
      host.append(exportBlock());
      return;
    }

    if (finished) {
      const total = stats.right + stats.wrong;
      host.append(h("div", { class: "fc-done" },
        h("p", { class: "empty-title", text: t("flashcards.roundDone") }),
        h("p", { class: "fc-score" }, h("strong", { text: t("flashcards.right", { count: stats.right }) }),
          t("flashcards.scoreRest", { wrong: t("flashcards.wrong", { count: stats.wrong }), cards: t("flashcards.cardsCount", { count: total }) })),
        h("p", { text: nextReviewText() }),
        h("div", { class: "row" },
          stats.wrong ? btn(t("flashcards.reviewAgain"), { kind: "primary", onClick: () => start(mode) }) : null,
          btn(t("flashcards.seeAll"), { onClick: () => start("all") }))));
      host.append(exportBlock());
      return;
    }

    const card = byId(queue[idx]);
    const box = card.box || 1;
    host.append(h("div", { class: "fc-count" },
      h("span", { text: t("flashcards.cardOf", { n: idx + 1, total: queue.length }) }),
      h("span", { class: "leitner", title: t("flashcards.boxTitle", { n: box }) }, t("flashcards.box", { n: box }),
        h("span", { class: "boxes", "aria-hidden": "true" }, [1, 2, 3, 4, 5].map((n) => h("i", { class: n <= box ? "on" : "" }))))),
      h("div", { class: "fc-bar", role: "progressbar", "aria-valuemin": "0", "aria-valuemax": String(queue.length), "aria-valuenow": String(idx), "aria-label": t("flashcards.progress") },
        h("i", { style: `width:${(idx / queue.length) * 100}%` })));

    const flashcard = h("div", { class: `flashcard${flipped ? " flipped" : ""}`, role: "button", tabindex: "0", "aria-pressed": String(flipped), "aria-label": t("flashcards.cardAria"), onClick: () => flip() },
      h("div", { class: "flashcard-inner" },
        h("div", { class: "face front" },
          h("div", { class: "topic-line", text: card.topic || "" }),
          h("p", { class: "q", text: card.front })),
        h("div", { class: "face back", "aria-hidden": String(!flipped) },
          h("div", { class: "topic-line", text: t("flashcards.answer") }),
          (() => { const p = h("div", { class: "a" }); renderInto(p, card.back); return p; })(),
          card.source ? (() => { const s = h("div", { class: "src-line" }); renderInto(s, card.source); return s; })() : null)));
    flashcard.addEventListener("keydown", (e) => { if (e.key === " " || e.key === "Enter") { e.preventDefault(); flip(); } });
    host.append(h("div", { class: "flashcard-stage" }, flashcard));
    host.append(h("p", { class: "fc-hint", text: flipped ? t("flashcards.hintFlipped") : t("flashcards.hintFront") }));

    const out = h("div", { class: "explain md prose", "aria-live": "polite" });
    const acts = h("div", { class: "fc-actions" },
      btn(t("flashcards.missed"), { cls: "answer-btn wrong", aria: t("flashcards.missedAria"), onClick: () => answer(false) }),
      btn(t("flashcards.gotIt"), { cls: "answer-btn right", aria: t("flashcards.gotItAria"), onClick: () => answer(true) }));
    acts.querySelectorAll("button").forEach((b) => (b.disabled = !flipped || !!answered));
    if (answered === "wrong") {
      acts.replaceChildren();
      const ex = btn(t("common.explain"), { kind: "primary" });
      ex.addEventListener("click", () => explain(card, out, ex));
      acts.append(ex, btn(idx + 1 >= queue.length ? t("common.seeResult") : t("flashcards.nextCard"), { onClick: next }));
    }
    host.append(acts, out);
    host.append(exportBlock());
  }

  function exportBlock() {
    return h("div", { class: "fc-export" },
      btn(t("flashcards.exportAnki"), { icon: "download", kind: "ghost", onClick: exportAnki }),
      h("p", { class: "hint", text: t("flashcards.ankiHint") }));
  }

  const unbind = bindKeys((e) => {
    if (e.key === " " || e.key === "Enter") {
      if (answered === "wrong" && e.key === "Enter") { next(); e.preventDefault(); return; }
      if (e.key === " ") { e.preventDefault(); flip(); }
    } else if (e.key === "1") answer(false);
    else if (e.key === "2") answer(true);
    else if (e.key === "ArrowRight" && answered === "wrong") next();
  });

  start(mode);
  return () => { unbind(); explainReq?.cancel(); };
}
