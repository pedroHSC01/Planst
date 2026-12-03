// Appearance: light/dark mode (the top bar button toggles light ↔ dark), palette, text size and
// reading font. Settings › Appearance has the full choice. Everything is applied by theme-init.js.
import { svg } from "./icons.js";
import { t } from "./i18n.js";

const T = () => window.__planstTheme;
/** Mode preferences, in the order Settings shows them. Labels: theme.<id>. */
export const THEMES = ["light", "dark", "system"];
/** Palettes. Labels: theme.palette.<id>. */
export const PALETTES = ["notebook", "forest", "sepia", "ocean", "amethyst", "contrast"];
/** Text sizes. Labels: theme.size.<id>. */
export const SIZES = ["small", "medium", "large"];
/** Reading fonts (answers and notes). Labels: theme.reading.<id>. */
export const READING = ["serif", "sans"];

export const getTheme = () => T().pref();
export const isDark = () => document.documentElement.dataset.theme === "dark";

function store(key, value) {
  try { localStorage.setItem(key, value); } catch { /* no storage: it only lasts for this session */ }
  T().apply();
  syncButton();
}

export function setTheme(pref) {
  store(T().KEY, pref);
}

/** "palette", "size" or "reading". */
export const getOption = (name) => T().option(name);
export function setOption(name, value) {
  store(T().OPTIONS[name].key, value);
}

/** The whole appearance, to put it back when Settings is cancelled. */
export const snapshot = () => ({ theme: getTheme(), palette: getOption("palette"), size: getOption("size"), reading: getOption("reading") });
export function restore(snap) {
  setTheme(snap.theme);
  for (const name of ["palette", "size", "reading"]) setOption(name, snap[name]);
}

function syncButton() {
  const b = document.getElementById("btn-theme");
  if (!b) return;
  const dark = isDark();
  b.innerHTML = svg(dark ? "sun" : "moon", 20);
  const label = dark ? t("theme.useLight") : t("theme.useDark");
  b.setAttribute("aria-label", label);
  b.title = label;
}

export function initTheme() {
  const b = document.getElementById("btn-theme");
  b.addEventListener("click", () => setTheme(isDark() ? "light" : "dark"));
  window.matchMedia("(prefers-color-scheme: dark)").addEventListener("change", syncButton);
  syncButton();
}
