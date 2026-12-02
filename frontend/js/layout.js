// Workspace layout classes (collapsed panels, reader, viewer, full screen).
import { svg } from "./icons.js";
import { t } from "./i18n.js";
const ws = () => document.getElementById("notebook");

export const setFlag = (name, on) => ws().classList.toggle(name, !!on);
export const hasFlag = (name) => ws().classList.contains(name);

export function setCollapsed(which, collapsed) {
  setFlag(`${which}-collapsed`, collapsed);
  const b = document.getElementById(`collapse-${which}`);
  b.setAttribute("aria-expanded", String(!collapsed));
  b.setAttribute("aria-label", t(`layout.${collapsed ? "expand" : "collapse"}.${which}`));
  b.title = b.getAttribute("aria-label");
  const left = which === "src" ? !collapsed : collapsed;
  b.innerHTML = svg(left ? "chevL" : "chevR", 18);
}

export function initLayout() {
  for (const which of ["src", "studio"]) {
    setCollapsed(which, false);
    document.getElementById(`collapse-${which}`).addEventListener("click", () => setCollapsed(which, !hasFlag(`${which}-collapsed`)));
  }
}

export function resetLayout() {
  for (const f of ["reader-open", "viewer-open", "viewer-full"]) setFlag(f, false);
  setCollapsed("src", false);
  setCollapsed("studio", false);
}

/** On narrow windows the sources panel gives way to the viewer. */
export function makeRoomForViewer() {
  if (window.innerWidth < 1300) setCollapsed("src", true);
}
