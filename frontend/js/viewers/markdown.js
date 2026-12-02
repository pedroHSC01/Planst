// Viewer for text notes (briefing, guide, FAQ…): rendered markdown with Copy and Export.
import { invoke } from "../api.js";
import { h, btn, toast, slug } from "../util.js";
import { renderInto } from "../markdown.js";
import { t } from "../i18n.js";

export function renderMarkdownViewer(host, { note }) {
  const text = note.content || (note.data ? "```json\n" + JSON.stringify(note.data, null, 2) + "\n```" : "");
  const bar = h("div", { class: "viewer-tools" },
    btn(t("common.copy"), { icon: "copy", onClick: async () => {
      try { await navigator.clipboard.writeText(text); toast(t("common.copied")); } catch { toast(t("common.copyFailed"), { error: true }); }
    } }),
    btn(t("viewer.exportMd"), { icon: "download", onClick: async () => {
      try {
        const path = await invoke("save_text_file", { defaultName: `${slug(note.title)}.md`, content: text });
        if (path) toast(t("viewer.savedTo", { path }));
      } catch (e) { toast(String(e), { error: true }); }
    } }));
  const doc = h("article", { class: "md prose doc" });
  renderInto(doc, text);
  host.append(bar, doc);
}
