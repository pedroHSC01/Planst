// Quiz: one question at a time, hint, explanation, why each wrong option is wrong, result by topic.
import { ask } from "../api.js";
import { emit } from "../store.js";
import { h, btn, bindKeys } from "../util.js";
import { renderInto } from "../markdown.js";
import { buildSourcesBlock, studioSystem, explainQuizPrompt, guidedFromTopic } from "../prompts.js";
import { t } from "../i18n.js";

const L = "ABCD";

export function renderQuiz(host, ctx) {
  const { note, notebook } = ctx;
  const qs = note.data.questions;
  note.data.attempts ||= [];
  let i = 0, picked = null, hintOn = false, answers = [], done = false, explainReq = null;

  function pick(n) {
    if (picked != null || done) return;
    picked = n;
    answers[i] = n;
    draw();
  }
  function next() {
    explainReq?.cancel();
    if (i + 1 >= qs.length) finish(); else { i++; picked = null; hintOn = false; draw(); }
  }
  function finish() {
    done = true;
    const byTopic = {};
    qs.forEach((q, k) => {
      const entry = (byTopic[q.topic || t("studio.defaultTopic")] ||= { right: 0, total: 0 });
      entry.total++;
      if (answers[k] === q.answer) entry.right++;
    });
    const right = qs.filter((q, k) => answers[k] === q.answer).length;
    note.data.attempts.push({ date: new Date().toISOString(), right, total: qs.length, byTopic });
    ctx.save();
    draw();
  }
  function restart() { explainReq?.cancel(); i = 0; picked = null; hintOn = false; answers = []; done = false; draw(); }

  async function explain(q, out, button) {
    button.disabled = true;
    out.classList.add("on");
    out.replaceChildren(h("span", { class: "typing", role: "status", "aria-label": t("flashcards.explaining") }, h("i"), h("i"), h("i")));
    let raf = 0, txt = "";
    try {
      const { block } = buildSourcesBlock(notebook.sources);
      explainReq = ask({ system: studioSystem(block), messages: [{ role: "user", content: explainQuizPrompt(q, picked) }],
        onChunk: (_, full) => { txt = full; if (!raf) raf = requestAnimationFrame(() => { raf = 0; renderInto(out, txt); }); } });
      renderInto(out, await explainReq);
    } catch (e) {
      if (e.name !== "Cancelled") { out.replaceChildren(h("p", { class: "error-text", text: e.message })); button.disabled = false; }
    }
  }

  function draw() {
    host.replaceChildren();
    if (done) return drawResult();
    const q = qs[i];
    const answeredNow = picked != null;
    host.append(
      h("div", { class: "fc-count" }, h("span", { text: t("quiz.questionOf", { n: i + 1, total: qs.length }) }), q.topic ? h("span", { class: "topic-tag", text: q.topic }) : null,
        h("div", { class: "fc-bar", role: "progressbar", "aria-valuemin": "0", "aria-valuemax": String(qs.length), "aria-valuenow": String(i), "aria-label": t("quiz.progress") },
          h("i", { style: `width:${(i / qs.length) * 100}%` }))),
      h("h4", { class: "quiz-q", text: q.question }));

    const list = h("ol", { class: "alts", role: "list" });
    q.options.forEach((opt, n) => {
      const isRight = n === q.answer, isPick = n === picked;
      const cls = answeredNow ? (isRight ? " right" : isPick ? " wrong" : " muted") : "";
      const why = answeredNow && !isRight && q.whyWrong?.[n];
      const state = answeredNow ? (isRight ? t("quiz.ariaCorrect") : isPick ? t("quiz.ariaWrongPick") : "") : "";
      list.append(h("li", {},
        h("button", { type: "button", class: `alt${cls}`, disabled: answeredNow, "aria-label": t("quiz.optionAria", { letter: L[n], text: opt }) + state, onClick: () => pick(n) },
          h("span", { class: "alt-letter", "aria-hidden": "true", text: L[n] }),
          h("span", { class: "alt-text" }, h("span", { text: opt }),
            answeredNow && (isRight || isPick) ? h("strong", { class: "alt-flag", text: isRight ? t("quiz.flagCorrect") : t("quiz.flagYours") }) : null,
            why ? h("span", { class: "alt-why", text: why }) : null))));
    });
    host.append(list);

    if (!answeredNow) {
      host.append(h("div", { class: "quiz-foot" },
        q.hint ? btn(hintOn ? t("quiz.hideHint") : t("quiz.showHint"), { kind: "ghost", onClick: () => { hintOn = !hintOn; draw(); } }) : null,
        h("span", { class: "hint", text: t("quiz.keysHint") })));
      if (hintOn && q.hint) host.append(h("p", { class: "quiz-hint", text: q.hint }));
      return;
    }
    const ok = picked === q.answer;
    const fb = h("div", { class: `feedback ${ok ? "right" : "wrong"}`, role: "status" }, h("strong", { text: ok ? t("quiz.right") : t("quiz.wrong", { letter: L[q.answer] }) }));
    const exp = h("div", { class: "md prose" });
    renderInto(exp, q.explanation || "");
    fb.append(exp);
    host.append(fb);
    const out = h("div", { class: "explain md prose", "aria-live": "polite" });
    const acts = h("div", { class: "fc-actions" });
    if (!ok) { const ex = btn(t("common.explain"), { kind: "primary" }); ex.addEventListener("click", () => explain(q, out, ex)); acts.append(ex); }
    acts.append(btn(i + 1 >= qs.length ? t("common.seeResult") : t("quiz.next"), { kind: ok ? "primary" : "", onClick: next }));
    host.append(acts, out);
  }

  /** Mastery of a topic: [css class, label key]. */
  function status(p) { return p >= 0.8 ? ["mastered", "quiz.mastered"] : p >= 0.5 ? ["review", "quiz.review"] : ["weak", "quiz.weak"]; }

  function drawResult() {
    const last = note.data.attempts.at(-1);
    const topics = Object.entries(last.byTopic).map(([topic, v]) => ({ topic, ...v, p: v.right / v.total }));
    host.append(
      h("div", { class: "fc-done" },
        h("p", { class: "empty-title", text: t("quiz.done") }),
        h("p", { class: "quiz-score" }, h("strong", { text: t("quiz.scoreOf", { right: last.right, total: last.total }) }),
          t("quiz.scoreRest", { count: last.right, pct: Math.round((last.right / last.total) * 100) })),
        note.data.attempts.length > 1 ? h("p", { class: "hint", text: t("quiz.attempts", { count: note.data.attempts.length, best: Math.max(...note.data.attempts.map((x) => x.right)), total: last.total }) }) : null));
    const tbl = h("table", { class: "res-table" },
      h("thead", {}, h("tr", {}, h("th", { text: t("quiz.colTopic") }), h("th", { text: t("quiz.colRight") }), h("th", { text: t("quiz.colStatus") }))),
      h("tbody", {}, topics.map((r) => { const [cls, label] = status(r.p);
        return h("tr", {}, h("td", { text: r.topic }), h("td", { text: `${r.right}/${r.total}` }), h("td", {}, h("span", { class: `status ${cls}` }, h("i", { "aria-hidden": "true" }), t(label)))); })));
    host.append(h("div", { class: "tbl" }, tbl));

    const weak = topics.filter((r) => r.p < 0.5);
    const toReview = topics.filter((r) => r.p >= 0.5 && r.p < 0.8);
    const target = weak.length ? weak : toReview;
    const worst = [...topics].sort((a, b) => a.p - b.p)[0];
    host.append(h("div", { class: "row res-actions" },
      target.length ? btn(t("quiz.redoWeak"), { kind: "primary", onClick: () => emit("studio:generate", { kind: "quiz", opts: t("quiz.onlyTopics", { topics: target.map((r) => r.topic).join(", ") }) }) }) : null,
      worst && worst.p < 1 ? btn(t("quiz.studyGuided"), { onClick: () => emit("chat:send", { mode: "guided", text: guidedFromTopic((target[0] || worst).topic) }) }) : null,
      btn(t("quiz.redo"), { kind: "ghost", onClick: restart })));
  }

  const unbind = bindKeys((e) => {
    if (done) return;
    if (/^[1-4]$/.test(e.key)) pick(Number(e.key) - 1);
    else if ((e.key === "Enter" || e.key === "ArrowRight") && picked != null) { e.preventDefault(); next(); }
  });
  draw();
  return () => { unbind(); explainReq?.cancel(); };
}
