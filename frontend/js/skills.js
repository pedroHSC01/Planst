// skills.js: loads the prompt files in frontend/skills/ and fills in their placeholders.
// The syntax is documented in frontend/skills/README.md.
//
// The installed app also has a user copy of these files (see src-tauri/src/skills.rs): edits there
// win over the bundled files and survive updates. If an edited file breaks a prompt, the bundled
// version is used instead, so a bad edit never stops the app.
import { invoke } from "./api.js";

/** Every prompt file the app uses, without ".md". A new file must be added here. */
export const FILES = [
  "shared/base",
  "shared/citations",
  "shared/customizations",
  "shared/aux-materials",
  "shared/pedagogy",
  "shared/answer-style",
  "study-notebook/chat",
  "study-notebook/studio",
  "study-notebook/overview",
  "study-notebook/aux-suggest",
  "study-notebook/outputs/briefing",
  "study-notebook/outputs/study-guide",
  "study-notebook/outputs/faq",
  "study-notebook/outputs/timeline",
  "study-notebook/outputs/mind-map",
  "study-notebook/outputs/glossary",
  "study-notebook/outputs/podcast",
  "study-notebook/outputs/report",
  "study-notebook/outputs/cornell",
  "study-notebook/outputs/exercises",
  "study-notebook/outputs/feynman",
  "guided-study/tutor",
  "flashcards-quiz/flashcards",
  "flashcards-quiz/quiz",
  "flashcards-quiz/explain-quiz",
  "flashcards-quiz/explain-card",
];

const bundled = new Map(); // path → raw text shipped with this version
let cache = new Map();      // path → cleaned text in use (the user's edit, or the bundled one)
let fallback = new Map();   // cleaned bundled texts, used when an edited file fails to render

/**
 * Fetches every file in FILES, then lets the backend reconcile them with the user's skills folder.
 * Call once at startup, before any render(). Returns {conflicts, edited} (paths) for a notice.
 */
export async function loadSkills() {
  await Promise.all(FILES.map(async (path) => {
    const res = await fetch(`skills/${path}.md`);
    if (!res.ok) throw new Error(`skills/${path}.md: HTTP ${res.status}`);
    bundled.set(path, await res.text());
  }));
  fallback = new Map([...bundled].map(([p, text]) => [p, clean(text)]));
  cache = new Map(fallback);
  try {
    const result = await invoke("skills_sync", { bundled: Object.fromEntries(bundled) });
    for (const [path, text] of Object.entries(result?.files || {})) {
      if (bundled.has(path)) cache.set(path, clean(text));
    }
    return { conflicts: result?.conflicts || [], edited: result?.edited || [] };
  } catch (e) {
    console.warn("skills: could not sync the user's skills folder; using the bundled files", e);
    return { conflicts: [], edited: [] };
  }
}

/** Removes the frontmatter and the <!-- comments --> meant for whoever edits the file. */
function clean(text) {
  return text
    .replace(/\r\n/g, "\n")
    .replace(/^---\n[\s\S]*?\n---\n/, "")
    .replace(/<!--[\s\S]*?-->\n?/g, "");
}

function source(path, from = cache) {
  const text = from.get(path);
  if (text == null) throw new Error(`Skill file not loaded: skills/${path}.md (is it listed in FILES in js/skills.js?)`);
  return text;
}

/** Pastes {{> path}} includes, recursively. */
function expandIncludes(text, from, depth = 0) {
  if (depth > 8) throw new Error("skills: includes nested too deep (a file including itself?)");
  return text.replace(/\{\{>\s*([\w\-/]+)\s*\}\}/g, (_, path) => expandIncludes(source(path, from), from, depth + 1));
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
  try {
    return renderFrom(cache, path, vars);
  } catch (e) {
    if (cache === fallback) throw e;
    console.warn(`skills/${path}.md: the edited version failed (${e.message}); using the bundled one`);
    return renderFrom(fallback, path, vars);
  }
}

function renderFrom(from, path, vars) {
  let text = expandIncludes(source(path, from), from);
  text = text.replace(/\{\{#if\s+([\w.]+)\s*\}\}([\s\S]*?)(?:\{\{else\}\}([\s\S]*?))?\{\{\/if\}\}/g,
    (_, key, yes, no = "") => (isSet(lookup(vars, key)) ? yes : no));
  text = text.replace(/\{\{\s*([\w.]+)\s*\}\}/g, (match, key) => {
    const value = lookup(vars, key);
    if (value == null) { console.warn(`skills/${path}.md: no value for {{${key}}}`); return ""; }
    return String(value);
  });
  return text.replace(/\n{3,}/g, "\n\n").trim();
}
