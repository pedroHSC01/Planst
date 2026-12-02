// util.js: DOM helpers, dialogs, toasts and small formatters.
import { svg } from "./icons.js";
import { t, getLanguage } from "./i18n.js";

/** Creates an element: h("div", {class: "x", onClick}, ...children) */
export function h(tag, props = {}, ...kids) {
  const e = document.createElement(tag);
  for (const [k, v] of Object.entries(props || {})) {
    if (v == null || v === false) continue;
    if (k === "class") e.className = v;
    else if (k === "text") e.textContent = v;
    else if (k === "html") e.innerHTML = v; // only for internal strings (icons)
    else if (k === "dataset") Object.assign(e.dataset, v);
    else if (k.startsWith("on")) e.addEventListener(k.slice(2).toLowerCase(), v);
    else e.setAttribute(k, v === true ? "" : v);
  }
  for (const kid of kids.flat(Infinity)) {
    if (kid == null || kid === false) continue;
    e.append(kid.nodeType ? kid : document.createTextNode(String(kid)));
  }
  return e;
}

/** Button with an icon and/or text. */
export function btn(label, { icon, kind = "", onClick, aria, title, type = "button", cls = "" } = {}) {
  const b = h("button", { type, class: `btn ${kind} ${cls}`.trim(), title, "aria-label": aria });
  if (icon) b.insertAdjacentHTML("beforeend", svg(icon, 16));
  if (label) b.append(h("span", { text: label }));
  if (onClick) b.addEventListener("click", onClick);
  return b;
}
export function iconBtn(icon, aria, onClick, cls = "") {
  const b = h("button", { type: "button", class: `icon-btn ${cls}`.trim(), "aria-label": aria, title: aria, html: svg(icon, 18) });
  if (onClick) b.addEventListener("click", onClick);
  return b;
}

/** Short month name without the trailing dot some languages add ("nov." → "nov"). */
const monthShort = (d) => new Intl.DateTimeFormat(getLanguage(), { month: "short" }).format(d).replace(/\.$/, "");

/** "12 nov" / "Nov 12". */
export function shortDate(d = new Date()) {
  return t("date.short", { day: d.getDate(), month: monthShort(d) });
}

/** Relative date: "just now", "5 min ago", "yesterday", "Nov 12". */
export function relDate(iso) {
  const ms = Date.parse(iso);
  if (!ms) return "";
  const min = Math.floor((Date.now() - ms) / 60000);
  if (min < 1) return t("date.now");
  if (min < 60) return t("date.minutesAgo", { count: min });
  const hrs = Math.floor(min / 60);
  if (hrs < 24) return t("date.hoursAgo", { count: hrs });
  const days = Math.floor(hrs / 24);
  if (days === 1) return t("date.yesterday");
  if (days < 7) return t("date.daysAgo", { count: days });
  const d = new Date(ms);
  if (d.getFullYear() === new Date().getFullYear()) return shortDate(d);
  return t("date.shortYear", { day: d.getDate(), month: monthShort(d), year: d.getFullYear() });
}

/**
 * "850 characters" / "13k characters". With `precise`, thousands under 10k keep one decimal
 * ("1.5k characters"), as in the chat footer.
 */
export function fmtChars(n, precise = false) {
  if (n < 1000) return t("chars.count", { count: n });
  const k = precise && n < 10000
    ? new Intl.NumberFormat(getLanguage(), { minimumFractionDigits: 1, maximumFractionDigits: 1 }).format(n / 1000)
    : Math.round(n / 1000);
  return t("chars.thousands", { count: k });
}

export const uid = (p = "n") => `${p}_${Date.now().toString(36)}${Math.random().toString(36).slice(2, 6)}`;
export const basename = (p) => String(p).split(/[\\/]/).pop();
export const slug = (s) => String(s).normalize("NFD").replace(/[̀-ͯ]/g, "").toLowerCase().replace(/[^a-z0-9]+/g, "-").replace(/^-|-$/g, "") || "note";

/** Short notice at the bottom. `persistent` keeps it until the user acts on it or closes it. */
export function toast(message, { error = false, action, persistent = false } = {}) {
  const box = document.getElementById("toasts");
  const el = h("div", { class: `toast${error ? " error" : ""}` }, h("span", { text: message }));
  if (action) el.append(h("button", { type: "button", class: "toast-act", text: action.label, onClick: () => { action.onClick(); el.remove(); } }));
  if (persistent) el.append(h("button", { type: "button", class: "toast-act", "aria-label": t("common.close"), text: "×", onClick: () => el.remove() }));
  box.append(el);
  if (!persistent) setTimeout(() => el.remove(), action ? 7000 : error ? 6500 : 3500);
}

/** Opens a modal <dialog>. actions: [{label, kind, onClick(close) -> false keeps it open}] */
export function openDialog({ title, body, actions = [], cls = "" }) {
  const dlg = h("dialog", { class: `dlg ${cls}`.trim(), "aria-label": title });
  const close = () => dlg.close();
  const foot = h("div", { class: "dlg-foot" }, actions.map((a) =>
    h("button", { type: "button", class: `btn ${a.kind || ""}`, text: a.label, onClick: async () => { if ((await a.onClick?.(close)) !== false) close(); } })));
  dlg.append(h("h2", { class: "dlg-title", text: title }), h("div", { class: "dlg-body" }, body), foot);
  dlg.addEventListener("close", () => dlg.remove());
  document.body.append(dlg);
  dlg.showModal();
  return { dlg, close };
}

export function confirmDialog({ title, message, confirmLabel = t("common.confirm"), danger = false }) {
  return new Promise((resolve) => {
    let ok = false;
    const { dlg } = openDialog({
      title, body: h("p", { text: message }),
      actions: [
        { label: t("common.cancel"), kind: "ghost" },
        { label: confirmLabel, kind: danger ? "danger" : "primary", onClick: () => { ok = true; } },
      ],
    });
    dlg.addEventListener("close", () => resolve(ok));
  });
}

/** Keyboard shortcuts for a viewer; ignores text fields, buttons and open dialogs. */
export function bindKeys(fn) {
  const handler = (e) => {
    if (document.querySelector("dialog[open]")) return;
    if (e.ctrlKey || e.metaKey || e.altKey) return;
    const target = e.target;
    if (target && (target.closest?.("input,textarea,select,button,a"))) return;
    fn(e);
  };
  document.addEventListener("keydown", handler);
  return () => document.removeEventListener("keydown", handler);
}
