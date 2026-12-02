// i18n.js: interface translations. The texts live in frontend/locales/<language>.js.
import en from "../locales/en.js";
import ptBR from "../locales/pt-BR.js";

const DICTS = { en, "pt-BR": ptBR };

/** Languages offered in Settings › Language ("system" follows the operating system). */
export const LANGUAGES = [
  { id: "pt-BR", label: "Português (Brasil)" },
  { id: "en", label: "English" },
];

let lang = "en";

/** Turns a saved preference ("pt-BR", "en", "system" or nothing) into a supported language. */
export function resolveLanguage(pref) {
  if (DICTS[pref]) return pref;
  return String(navigator.language || "").toLowerCase().startsWith("pt") ? "pt-BR" : "en";
}

export function setLanguage(l) {
  lang = DICTS[l] ? l : "en";
  document.documentElement.lang = lang;
}

export function getLanguage() {
  return lang;
}

function lookup(dict, key) {
  return key.split(".").reduce((v, k) => (v == null ? undefined : v[k]), dict);
}

/**
 * Translates a key such as "chat.placeholder". `{name}` in the text is replaced by params.name.
 * A value like {one: "…", other: "…"} is a plural, chosen by params.count.
 * Missing keys fall back to English, then to the key itself.
 */
export function t(key, params = {}) {
  let v = lookup(DICTS[lang], key);
  if (v == null || (typeof v === "object" && v.other == null)) v = lookup(en, key);
  if (v == null) { console.warn(`i18n: missing key "${key}"`); return key; }
  if (typeof v === "object") {
    if (v.other == null) { console.warn(`i18n: "${key}" is a group, not a text`); return key; }
    // Only 1 is singular. (Intl.PluralRules("pt") would also treat 0 as singular: "0 fonte".)
    v = v[Number(params.count) === 1 ? "one" : "other"] ?? v.other;
  }
  return String(v).replace(/\{(\w+)\}/g, (m, k) => (params[k] != null ? String(params[k]) : m));
}

/**
 * Fills static HTML: data-i18n (text), data-i18n-title, data-i18n-placeholder and
 * data-i18n-aria-label (attributes), each holding a key.
 */
export function applyI18n(root = document) {
  root.querySelectorAll("[data-i18n]").forEach((el) => { el.textContent = t(el.dataset.i18n); });
  for (const attr of ["title", "placeholder", "aria-label"]) {
    const data = `data-i18n-${attr}`;
    root.querySelectorAll(`[${data}]`).forEach((el) => el.setAttribute(attr, t(el.getAttribute(data))));
  }
}

/** Formats a date (Date or ISO string) in the current language. */
export function formatDate(d, opts = { day: "numeric", month: "short", year: "numeric" }) {
  return new Intl.DateTimeFormat(lang, opts).format(typeof d === "string" ? new Date(d) : d);
}
