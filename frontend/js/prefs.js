// prefs.js: study preferences (Settings › Study). They change how the AI answers in the chat and
// reach the skills as variables (see prompts.js common()). Kept in localStorage, like the appearance.

/** Each preference: its storage key, the allowed values (the first is the default). Labels: study.<name>.<value>. */
export const STUDY_PREFS = {
  length: { key: "planst-answer-length", values: ["balanced", "short", "detailed"] },
  tutor: { key: "planst-tutor-style", values: ["encouraging", "direct", "challenging"] },
};

export function getPref(name) {
  const p = STUDY_PREFS[name];
  let v = null;
  try { v = localStorage.getItem(p.key); } catch { /* no storage */ }
  return p.values.includes(v) ? v : p.values[0];
}

export function setPref(name, value) {
  const p = STUDY_PREFS[name];
  if (!p.values.includes(value)) return;
  try { localStorage.setItem(p.key, value); } catch { /* it only lasts for this session */ }
}

/** The variables the skills use: lengthShort / lengthBalanced / lengthDetailed and styleEncouraging / styleDirect / styleChallenging. */
export function prefVars() {
  const length = getPref("length");
  const tutor = getPref("tutor");
  const cap = (s) => s[0].toUpperCase() + s.slice(1);
  return { [`length${cap(length)}`]: true, [`style${cap(tutor)}`]: true };
}
