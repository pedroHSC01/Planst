// Tauri wrapper: invoke() and ask(), which streams the AI's answer through events.
import { t } from "./i18n.js";

const tauri = () => window.__TAURI__;
export const invoke = (cmd, args = {}) => tauri().core.invoke(cmd, args);

const pending = new Map();
let ready = null;

function initEvents() {
  if (!ready) {
    ready = Promise.all(["ai-chunk", "ai-done", "ai-error", "ai-tool"].map((name) =>
      tauri().event.listen(name, (e) => route(name, e.payload))));
  }
  return ready;
}

function route(name, p) {
  const r = p && pending.get(p.requestId);
  if (!r) return;
  if (name === "ai-tool") {
    r.onTool?.({ name: p.name, query: p.query || "" });
  } else if (name === "ai-chunk") {
    r.text += p.text || "";
    r.onChunk?.(p.text || "", r.text);
  } else if (name === "ai-done") {
    pending.delete(p.requestId);
    r.resolve(p.text || r.text);
  } else {
    pending.delete(p.requestId);
    r.reject(new Error(p.message || t("ai.unknownError")));
  }
}

/**
 * Sends a conversation to the AI (the active provider; `model` is an optional override).
 * `webSearch: true` offers the AI the web search tool (when it is on in Settings); `onTool({query})`
 * is called each time it searches.
 * Returns a Promise with the final text. `promise.cancel()` stops it: the Promise rejects
 * with Error.name === "Cancelled" and `err.partial` holds the text received so far.
 */
export function ask({ system, messages, onChunk, onTool, model, webSearch = false }) {
  const requestId = `r${Date.now().toString(36)}${Math.random().toString(36).slice(2, 6)}`;
  const entry = { text: "", onChunk, onTool };
  const promise = new Promise((resolve, reject) => {
    entry.resolve = resolve;
    entry.reject = reject;
    (async () => {
      await initEvents();
      pending.set(requestId, entry);
      await invoke("ai_send", { requestId, system, messages, webSearch, ...(model ? { model } : {}) });
    })().catch((e) => { pending.delete(requestId); reject(new Error(String(e?.message || e))); });
  });
  promise.cancel = () => {
    if (!pending.has(requestId)) return;
    pending.delete(requestId);
    invoke("ai_cancel", { requestId }).catch(() => {});
    const err = new Error(t("ai.cancelled"));
    err.name = "Cancelled";
    err.partial = entry.text;
    entry.reject(err);
  };
  return promise;
}
