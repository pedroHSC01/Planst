// Light/dark theme: the top bar button toggles light ↔ dark, Settings has the full choice.
import { svg } from "./icons.js";
import { t } from "./i18n.js";

const T = () => window.__planstTheme;
/** Theme preferences, in the order Settings shows them. Labels: theme.<id>. */
export const THEMES = ["light", "dark", "system"];

export const getTheme = () => T().pref();
export const isDark = () => document.documentElement.dataset.theme === "dark";

export function setTheme(pref) {
  try { localStorage.setItem(T().KEY, pref); } catch { /* no storage: it only lasts for this session */ }
  T().apply();
  syncButton();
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
