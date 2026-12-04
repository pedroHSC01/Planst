// store.js: global state, a tiny event bus and notebook persistence.
import { invoke } from "./api.js";
import { toast } from "./util.js";
import { t } from "./i18n.js";
import { migrateNotebook } from "./migrate.js";
import { notebookIcon } from "./icons.js";

const listeners = new Map();
export function on(evt, fn) {
  if (!listeners.has(evt)) listeners.set(evt, new Set());
  listeners.get(evt).add(fn);
  return () => listeners.get(evt).delete(fn);
}
export function emit(evt, data) {
  for (const fn of [...(listeners.get(evt) || [])]) {
    try { fn(data); } catch (e) { console.error(`error in the "${evt}" listener`, e); }
  }
}

/** Global state: the open notebook, the settings and the last ai_status. */
export const state = { notebook: null, settings: null, ai: null, languagePref: "system" };

/** Migrates an old notebook and fills in every field of the model, even if Rust returns a leaner one. */
export function normalize(nb) {
  migrateNotebook(nb);
  const now = new Date().toISOString();
  nb.title ||= t("notebook.untitled");
  nb.icon = notebookIcon(nb); // notebooks before 0.3.1 had an emoji instead
  nb.createdAt ||= now;
  nb.updatedAt ||= now;
  nb.sources = Array.isArray(nb.sources) ? nb.sources : [];
  nb.notes = Array.isArray(nb.notes) ? nb.notes : [];
  nb.chats = nb.chats || {};
  nb.chats.notebook = Array.isArray(nb.chats.notebook) ? nb.chats.notebook : [];
  nb.chats.guided = Array.isArray(nb.chats.guided) ? nb.chats.guided : [];
  nb.overview = nb.overview || null;
  nb.aux = Array.isArray(nb.aux) ? nb.aux.filter((m) => m && m.title) : [];
  nb.auxDismissed = Array.isArray(nb.auxDismissed) ? nb.auxDismissed : [];
  return nb;
}

let timer = null;
async function persist(nb) {
  try { await invoke("save_notebook", { notebook: nb }); }
  catch (e) { toast(t("errors.saveNotebook", { error: e }), { error: true }); }
}

/** Saves with a 600 ms debounce (right away if the notebook is no longer the open one). */
export function save(nb = state.notebook) {
  if (!nb) return;
  nb.updatedAt = new Date().toISOString();
  if (nb !== state.notebook) { persist(nb); return; }
  clearTimeout(timer);
  timer = setTimeout(() => { timer = null; persist(nb); }, 600);
}
export async function flush() {
  if (timer && state.notebook) {
    clearTimeout(timer); timer = null;
    await persist(state.notebook);
  }
}

export async function openNotebook(id) {
  const nb = normalize(await invoke("load_notebook", { id }));
  state.notebook = nb;
  emit("notebook:open", nb);
}
export async function closeNotebook() {
  emit("notebook:closing");
  await flush();
  state.notebook = null;
  emit("notebook:close");
}
window.addEventListener("beforeunload", () => { flush(); });
