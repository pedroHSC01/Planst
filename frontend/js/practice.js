// practice.js: reading the AI's JSON, Leitner spaced repetition and Anki export.

/** Extracts the first ```json block (or the first {...} object) from an answer. */
export function parseJsonFromText(text) {
  const fence = text.match(/```(?:json)?\s*([\s\S]*?)```/i);
  const raw = fence ? fence[1] : text.slice(text.indexOf("{"), text.lastIndexOf("}") + 1);
  return JSON.parse(raw);
}

/** Leitner: boxes 1..5 with intervals of 1, 2, 4, 8 and 16 days. */
export const LEITNER_DAYS = [1, 2, 4, 8, 16];

export function todayISO(today = new Date()) {
  return today.toISOString().slice(0, 10);
}

/** Moves a card after an answer: up one box when right, back to box 1 when wrong. */
export function leitnerUpdate(card, wasRight, today = new Date()) {
  const box = wasRight ? Math.min(5, (card.box || 1) + 1) : 1;
  const next = new Date(today);
  next.setDate(next.getDate() + LEITNER_DAYS[box - 1]);
  return {
    ...card,
    box,
    due: todayISO(next),
    rightCount: (card.rightCount || 0) + (wasRight ? 1 : 0),
    wrongCount: (card.wrongCount || 0) + (wasRight ? 0 : 1),
  };
}

export function isDue(card, today = new Date()) {
  return !card.due || card.due <= todayISO(today);
}

/** Anki export: front<TAB>back<TAB>tags, one line per card, no header. */
export function toAnki(cards, notebookTitle, fallbackTag = "general") {
  const tag = (s) => String(s || fallbackTag).trim().replace(/\s+/g, "_");
  const clean = (s) => String(s || "").replace(/[\t\r\n]+/g, " ").trim();
  return cards
    .map((c) => `${clean(c.front)}\t${clean(c.back)} ${clean(c.source)}\t${tag(notebookTitle)}::${tag(c.topic)}`)
    .join("\n");
}
