// Home screen: the grid of notebooks.
import { invoke } from "./api.js";
import { openNotebook } from "./store.js";
import { h, iconBtn, toast, confirmDialog, relDate } from "./util.js";
import { svg, notebookIcon } from "./icons.js";
import { t } from "./i18n.js";
import { isUntitled } from "./migrate.js";

const root = () => document.getElementById("home");

/** The name shown for a notebook; "untitled" ones follow the interface language. */
const shownTitle = (title) => (isUntitled(title) ? t("notebook.untitled") : title);

export async function renderHome() {
  const el = root();
  let list = [];
  try { list = await invoke("list_notebooks"); } catch (e) { toast(t("home.errors.list", { error: e }), { error: true }); }
  el.replaceChildren();
  el.append(h("div", { class: "home-inner" },
    h("div", { class: "home-head" },
      h("h1", { text: t("home.title") }),
      h("p", { text: list.length ? t("home.subtitleSome") : t("home.subtitleNone") })),
    h("ul", { class: "nb-grid" },
      h("li", {}, h("button", { type: "button", class: "nb-card new", onClick: create },
        h("span", { class: "nb-plus", html: svg("plus", 26) }), h("span", { class: "nb-name", text: t("home.newNotebook") }))),
      list.map((n) => h("li", { class: "nb-wrap" },
        h("button", { type: "button", class: "nb-card", onClick: () => openNotebook(n.id) },
          h("span", { class: "nb-icon", html: svg(notebookIcon(n), 34) }),
          h("span", { class: "nb-name", text: n.title ? shownTitle(n.title) : t("home.untitled") }),
          h("span", { class: "nb-meta", text: `${t("sources.count", { count: n.sourceCount || 0 })} · ${relDate(n.updatedAt)}` })),
        iconBtn("trash", t("home.deleteAria", { title: shownTitle(n.title) }), () => remove(n), "nb-del danger-hover"))))));
}

async function create() {
  try {
    const nb = await invoke("create_notebook", { title: t("notebook.untitled") });
    await openNotebook(nb.id);
  } catch (e) { toast(t("home.errors.create", { error: e }), { error: true }); }
}

async function remove(n) {
  const ok = await confirmDialog({
    title: t("home.delete.title", { title: shownTitle(n.title) }), message: t("home.delete.message"),
    confirmLabel: t("common.delete"), danger: true,
  });
  if (!ok) return;
  try { await invoke("delete_notebook", { id: n.id }); toast(t("home.delete.done")); renderHome(); }
  catch (e) { toast(String(e), { error: true }); }
}
