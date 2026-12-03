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
  // WebKitGTK keeps the Studio grid's row heights from the middle of the panel-width
  // animation, so the cards' text spills over their borders. Lay the grid out again at the end.
  ws().addEventListener("transitionend", (e) => {
    if (e.target !== ws() || e.propertyName !== "grid-template-columns") return;
    for (const g of ws().querySelectorAll(".studio-grid")) {
      g.style.display = "block";
      void g.offsetHeight;
      g.style.display = "";
    }
  });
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
