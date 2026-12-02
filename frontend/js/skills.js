// skills.js: loads the prompt files in frontend/skills/ and fills in their placeholders.
// The syntax is documented in frontend/skills/README.md.

/** Every prompt file the app uses, without ".md". A new file must be added here. */
export const FILES = [
  "shared/base",
  "shared/citations",
  "shared/customizations",
  "study-notebook/chat",
  "study-notebook/studio",
  "study-notebook/overview",
  "study-notebook/outputs/briefing",
  "study-notebook/outputs/study-guide",
  "study-notebook/outputs/faq",
  "study-notebook/outputs/timeline",
  "study-notebook/outputs/mind-map",
  "study-notebook/outputs/glossary",
  "study-notebook/outputs/podcast",
  "study-notebook/outputs/report",
  "guided-study/tutor",
  "flashcards-quiz/flashcards",
  "flashcards-quiz/quiz",
  "flashcards-quiz/explain-quiz",
  "flashcards-quiz/explain-card",
];

const cache = new Map();

/** Fetches every file in FILES. Call once at startup, before any render(). */
export async function loadSkills() {
  await Promise.all(FILES.map(async (path) => {
    const res = await fetch(`skills/${path}.md`);
    if (!res.ok) throw new Error(`skills/${path}.md: HTTP ${res.status}`);
    cache.set(path, clean(await res.text()));
  }));
}

/** Removes the frontmatter and the <!-- comments --> meant for whoever edits the file. */
function clean(text) {
  return text
    .replace(/\r\n/g, "\n")
    .replace(/^---\n[\s\S]*?\n---\n/, "")
    .replace(/<!--[\s\S]*?-->\n?/g, "");
}

function source(path) {
  const text = cache.get(path);
  if (text == null) throw new Error(`Skill file not loaded: skills/${path}.md (is it listed in FILES in js/skills.js?)`);
  return text;
}

/** Pastes {{> path}} includes, recursively. */
function expandIncludes(text, depth = 0) {
  if (depth > 8) throw new Error("skills: includes nested too deep (a file including itself?)");
  return text.replace(/\{\{>\s*([\w\-/]+)\s*\}\}/g, (_, path) => expandIncludes(source(path), depth + 1));
}

function lookup(vars, key) {
  return key.split(".").reduce((v, k) => (v == null ? undefined : v[k]), vars);
}

function isSet(value) {
  return Array.isArray(value) ? value.length > 0 : typeof value === "string" ? value.trim() !== "" : Boolean(value);
}

/**
 * Renders a skill file with its variables. The steps run in this order on the template only,
 * so a variable's value (the student's sources, for example) is never read as template syntax:
 * includes, then {{#if}} blocks, then {{variables}} in a single pass.
 */
export function render(path, vars = {}) {
  let text = expandIncludes(source(path));
  text = text.replace(/\{\{#if\s+([\w.]+)\s*\}\}([\s\S]*?)(?:\{\{else\}\}([\s\S]*?))?\{\{\/if\}\}/g,
    (_, key, yes, no = "") => (isSet(lookup(vars, key)) ? yes : no));
  text = text.replace(/\{\{\s*([\w.]+)\s*\}\}/g, (match, key) => {
    const value = lookup(vars, key);
    if (value == null) { console.warn(`skills/${path}.md: no value for {{${key}}}`); return ""; }
    return String(value);
  });
  return text.replace(/\n{3,}/g, "\n\n").trim();
}
