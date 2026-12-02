// Frontend consistency checks, no dependencies. Run from anywhere: node tests/check-frontend.mjs
//  (a) every prompt file listed in FILES (frontend/js/skills.js) exists in frontend/skills/
//  (b) frontend/locales/en.js and pt-BR.js have exactly the same keys
import { existsSync } from "node:fs";
import { dirname, join } from "node:path";
import { fileURLToPath, pathToFileURL } from "node:url";

const root = join(dirname(fileURLToPath(import.meta.url)), "..");
const frontend = join(root, "frontend");
let failed = false;

function fail(message) {
  failed = true;
  console.error(`FAIL ${message}`);
}

// (a) skill files ---------------------------------------------------------
const { FILES } = await import(pathToFileURL(join(frontend, "js", "skills.js")).href);
if (!Array.isArray(FILES) || FILES.length === 0) {
  fail("js/skills.js does not export a non-empty FILES array");
} else {
  const missing = FILES.filter((path) => !existsSync(join(frontend, "skills", `${path}.md`)));
  for (const path of missing) fail(`missing skill file: frontend/skills/${path}.md`);
  if (missing.length === 0) console.log(`ok   ${FILES.length} skill files exist`);
}

// (b) locale keys ---------------------------------------------------------
/** Flattens nested objects to dotted keys. A plural object ({one, other}) counts as one key. */
function flatten(value, prefix = "", out = new Set()) {
  const isPlural = (o) => Object.keys(o).length > 0 && Object.keys(o).every((k) => k === "one" || k === "other");
  for (const [key, child] of Object.entries(value)) {
    const path = prefix ? `${prefix}.${key}` : key;
    if (child && typeof child === "object" && !Array.isArray(child) && !isPlural(child)) flatten(child, path, out);
    else out.add(path);
  }
  return out;
}

const en = flatten((await import(pathToFileURL(join(frontend, "locales", "en.js")).href)).default);
const pt = flatten((await import(pathToFileURL(join(frontend, "locales", "pt-BR.js")).href)).default);
const onlyEn = [...en].filter((k) => !pt.has(k)).sort();
const onlyPt = [...pt].filter((k) => !en.has(k)).sort();
for (const k of onlyEn) fail(`key only in en.js: ${k}`);
for (const k of onlyPt) fail(`key only in pt-BR.js: ${k}`);
if (onlyEn.length === 0 && onlyPt.length === 0) console.log(`ok   locales match (${en.size} keys)`);

process.exit(failed ? 1 : 0);
