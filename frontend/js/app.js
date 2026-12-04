// Entry point: loads the mock outside Tauri, sets the language, wires the modules and switches between home and notebook.
import { invoke } from "./api.js";
import { toast } from "./util.js";
import { state, on, emit, save, closeNotebook } from "./store.js";
import { svg, notebookIcon, NOTEBOOK_ICONS } from "./icons.js";
import { initLayout, resetLayout } from "./layout.js";
import { renderHome } from "./home.js";
import { initSources, openSource } from "./sources.js";
import { initChat } from "./chat.js";
import { initStudio } from "./studio.js";
import { openSettings, refreshConnection } from "./settings.js";
import { initTheme } from "./theme.js";
import { t, setLanguage, resolveLanguage, applyI18n } from "./i18n.js";
import { loadSkills } from "./skills.js";
import { initUpdates } from "./updates.js";
import { isUntitled } from "./migrate.js";

const $ = (id) => document.getElementById(id);

async function boot() {
  if (!window.__TAURI__) await import("./mock-tauri.js");
  try { state.settings = await invoke("get_settings"); } catch { /* carry on with the defaults */ }

  // language first, so everything built after this point is already translated
  const pref = state.settings?.language || "system";
  state.languagePref = pref;
  setLanguage(resolveLanguage(state.settings?.effectiveLanguage || pref));
  applyI18n();
  const skills = await loadSkills();

  initTheme();
  $("btn-settings").innerHTML = svg("sliders", 20);
  $("btn-settings").addEventListener("click", openSettings);
  $("btn-home").addEventListener("click", () => { if (state.notebook) closeNotebook(); });
  initLayout(); initSources(); initChat(); initStudio();

  const title = $("nb-title");
  title.addEventListener("input", () => { if (state.notebook) { state.notebook.title = title.value; save(); } });
  title.addEventListener("blur", () => {
    const nb = state.notebook;
    if (!nb) return;
    if (!title.value.trim()) title.value = t("notebook.untitled");
    nb.title = title.value.trim();
    save();
  });
  title.addEventListener("keydown", (e) => { if (e.key === "Enter") title.blur(); });
  $("nb-icon").addEventListener("click", toggleIconMenu);
  on("title", syncTitle);

  on("notebook:open", (nb) => {
    $("home").hidden = true;
    $("notebook").hidden = false;
    $("crumb").hidden = false;
    resetLayout();
    syncTitle();
    document.title = `${nb.title} · Planst`;
  });
  on("notebook:close", () => {
    closeIconMenu(false);
    $("notebook").hidden = true;
    $("crumb").hidden = true;
    $("home").hidden = false;
    document.title = "Planst";
    renderHome();
  });

  // delegated clicks: citations open the source; follow-up chips send the question
  document.addEventListener("click", (e) => {
    const cite = e.target.closest(".cite");
    if (cite) { openSource(cite.dataset.src, cite.dataset.page ? Number(cite.dataset.page) : null); return; }
    const chip = e.target.closest(".chip[data-q]");
    if (chip) emit("chat:send", { text: chip.dataset.q });
  });

  refreshConnection();
  // an update changed a skill the user had edited: their version stays, the new one sits beside it
  if (skills.conflicts.length) {
    toast(t("skills.conflicts", { count: skills.conflicts.length, files: skills.conflicts.map((p) => `${p}.new.md`).join(", ") }), { persistent: true });
  }
  initUpdates();
  renderHome();
}

function syncTitle() {
  const nb = state.notebook;
  if (!nb) return;
  // a notebook that was never named follows the interface language
  $("nb-title").value = isUntitled(nb.title) ? t("notebook.untitled") : nb.title;
  const icon = notebookIcon(nb);
  const b = $("nb-icon");
  b.innerHTML = svg(icon, 20);
  const label = t("notebook.changeIcon", { name: t(`notebook.icon.${icon}`) });
  b.setAttribute("aria-label", label);
  b.title = label;
  document.title = `${nb.title} · Planst`;
}

// ---------- notebook icon picker (the button before the title) ----------
let iconMenu = null;

function closeIconMenu(refocus = true) {
  if (!iconMenu) return;
  iconMenu.remove();
  iconMenu = null;
  document.removeEventListener("pointerdown", onOutside, true);
  $("nb-icon").setAttribute("aria-expanded", "false");
  if (refocus) $("nb-icon").focus();
}

function onOutside(e) {
  if (!iconMenu?.contains(e.target) && !$("nb-icon").contains(e.target)) closeIconMenu(false);
}

function toggleIconMenu() {
  if (iconMenu) return closeIconMenu();
  const nb = state.notebook;
  if (!nb) return;
  const current = notebookIcon(nb);
  const anchor = $("nb-icon");
  iconMenu = document.createElement("div");
  iconMenu.className = "icon-menu";
  iconMenu.setAttribute("role", "group");
  iconMenu.setAttribute("aria-label", t("notebook.iconMenu"));
  for (const name of NOTEBOOK_ICONS) {
    const b = document.createElement("button");
    b.type = "button";
    b.className = "icon-btn";
    b.innerHTML = svg(name, 20);
    b.title = t(`notebook.icon.${name}`);
    b.setAttribute("aria-label", b.title);
    b.setAttribute("aria-pressed", String(name === current));
    b.addEventListener("click", () => {
      nb.icon = name;
      save();
      syncTitle();
      closeIconMenu();
    });
    iconMenu.append(b);
  }
  // arrows move through the grid (5 per row); Escape closes
  iconMenu.addEventListener("keydown", (e) => {
    const items = [...iconMenu.querySelectorAll("button")];
    const i = items.indexOf(document.activeElement);
    const step = { ArrowRight: 1, ArrowLeft: -1, ArrowDown: 5, ArrowUp: -5 }[e.key];
    if (e.key === "Escape") { e.preventDefault(); e.stopPropagation(); closeIconMenu(); }
    else if (step && i >= 0) { e.preventDefault(); items[Math.min(items.length - 1, Math.max(0, i + step))].focus(); }
  });
  document.body.append(iconMenu);
  const r = anchor.getBoundingClientRect();
  iconMenu.style.left = `${Math.max(8, r.left)}px`;
  iconMenu.style.top = `${r.bottom + 6}px`;
  anchor.setAttribute("aria-expanded", "true");
  document.addEventListener("pointerdown", onOutside, true);
  (iconMenu.querySelector('[aria-pressed="true"]') || iconMenu.querySelector("button")).focus();
}

boot().catch((e) => {
  console.error(e);
  document.body.prepend(Object.assign(document.createElement("pre"), { textContent: t("app.startupError", { error: e.message }) }));
});
