// prompts.js: builds what is sent to the AI from the skill files in frontend/skills/.
// The wording lives in those markdown files; this module only picks the file and its variables.
import { render } from "./skills.js";
import { t } from "./i18n.js";
import { prefVars } from "./prefs.js";
import { NOTEBOOK_ICONS } from "./icons.js";

export const MAX_SOURCE_CHARS = 600_000; // ~150k tokens; sources beyond this are cut

/** Builds the <sources> block from the enabled sources. Returns {block, truncated, chars, count}. */
export function buildSourcesBlock(sources) {
  const active = sources.filter((s) => s.enabled);
  let budget = MAX_SOURCE_CHARS;
  let truncated = false;
  const parts = [];
  for (const s of active) {
    let text = s.text || "";
    if (text.length > budget) {
      text = text.slice(0, Math.max(0, budget)) + "\n[… source cut for length …]";
      truncated = true;
    }
    budget -= text.length;
    parts.push(`<source id="${s.id}" title="${escapeAttr(s.title)}" kind="${s.kind}">\n${text}\n</source>`);
    if (budget <= 0) break;
  }
  const block = parts.length
    ? `<sources>\n${parts.join("\n\n")}\n</sources>`
    : "<sources>\n(no active sources)\n</sources>";
  return { block, truncated, chars: parts.reduce((n, p) => n + p.length, 0), count: parts.length };
}

function escapeAttr(s) {
  return String(s ?? "").replace(/"/g, "'").replace(/[<>]/g, "");
}

/** Variables every skill file can use. */
function common(extra = {}) {
  return {
    language: t("ai.answerLanguage"),
    ui: { notebook: t("chat.mode.notebook"), guided: t("chat.mode.guided"), studio: t("studio.title") },
    ...prefVars(),
    ...extra,
  };
}

/** The auxiliary materials already in the notebook, one per line, for the `aux` variable. */
export function auxList(items = []) {
  return items.map((m) => `- [${m.kind}] ${m.title}`).join("\n");
}

/** Chat › Notebook mode (skill study-notebook). `aux` is the notebook's auxiliary materials. */
export function notebookSystem(sourcesBlock, aux = []) {
  return render("study-notebook/chat", common({ sources: sourcesBlock, aux: auxList(aux) }));
}

/** Chat › Guided study mode (skill guided-study). */
export function guidedSystem(sourcesBlock, hasSources, aux = []) {
  return render("guided-study/tutor", common({ sources: sourcesBlock, hasSources, aux: auxList(aux) }));
}

/** "Suggest more" in the auxiliary materials; the answer is JSON {materials: [...]}. */
export function auxSuggestPrompt(aux = [], count = 3, topics = []) {
  return render("study-notebook/aux-suggest", common({ count, aux: auxList(aux), topics: topics.join(", ") }));
}

/** System prompt for Studio outputs, the overview and the "Explain" buttons. */
export function studioSystem(sourcesBlock) {
  return render("study-notebook/studio", common({ sources: sourcesBlock }));
}

/** Overview request; the answer is JSON {suggestedTitle, icon, summary, topics, questions}. */
export function overviewPrompt() {
  return render("study-notebook/overview", common({ icons: NOTEBOOK_ICONS.join(", ") }));
}

const MD = "markdown";
const JSON_ = "json";

/**
 * Studio buttons, in display order. `kind` is also the note kind saved in the notebook.
 * Label and description come from i18n: studio.items.<kind>.label / .desc. `icon` is a name from icons.js.
 */
export const STUDIO = [
  { kind: "briefing", icon: "briefing", output: MD, skill: "study-notebook/outputs/briefing" },
  { kind: "guide", icon: "compass", output: MD, skill: "study-notebook/outputs/study-guide" },
  { kind: "faq", icon: "faq", output: MD, skill: "study-notebook/outputs/faq" },
  { kind: "timeline", icon: "timeline", output: MD, skill: "study-notebook/outputs/timeline" },
  { kind: "mindmap", icon: "mindmap", output: JSON_, skill: "study-notebook/outputs/mind-map" },
  { kind: "glossary", icon: "glossary", output: MD, skill: "study-notebook/outputs/glossary" },
  { kind: "podcast", icon: "mic", output: MD, skill: "study-notebook/outputs/podcast" },
  { kind: "report", icon: "report", output: MD, skill: "study-notebook/outputs/report" },
  { kind: "cornell", icon: "cornell", output: MD, skill: "study-notebook/outputs/cornell" },
  { kind: "exercises", icon: "worksheet", output: MD, skill: "study-notebook/outputs/exercises" },
  { kind: "feynman", icon: "bulb", output: MD, skill: "study-notebook/outputs/feynman" },
  { kind: "flashcards", icon: "flashcards", output: JSON_, skill: "flashcards-quiz/flashcards" },
  { kind: "quiz", icon: "quiz", output: JSON_, skill: "flashcards-quiz/quiz" },
];

export function studioLabel(kind) {
  return t(`studio.items.${kind}.label`);
}
export function studioDesc(kind) {
  return t(`studio.items.${kind}.desc`);
}

/** The request for one Studio button. `options` is the free "Customize" text. */
export function studioPrompt(item, options = "") {
  return render(item.skill, common({ options: String(options || "").trim() }));
}

const LETTERS = "ABCD";

/** "Explain" on a quiz question the student missed. `chosen` is the picked option's index. */
export function explainQuizPrompt(q, chosen) {
  return render("flashcards-quiz/explain-quiz", common({
    question: q.question,
    choices: q.options.map((a, i) => `${LETTERS[i]}) ${a}`).join(" | "),
    correct: LETTERS[q.answer],
    chosen: LETTERS[chosen],
  }));
}

/** "Explain" on a flashcard the student missed. */
export function explainCardPrompt(card) {
  return render("flashcards-quiz/explain-card", common({ front: card.front, back: card.back }));
}

/** The student's message that takes a weak quiz topic to Guided study (shown in the chat). */
export function guidedFromTopic(topic) {
  return t("guided.reviewTopic", { topic });
}
