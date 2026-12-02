// Native mind map: horizontal tree (root on the left), SVG connectors and collapsible nodes.
import { emit } from "../store.js";
import { h } from "../util.js";
import { t } from "../i18n.js";

const NODE_H = 46, ROW = 62, PAD = 20;
let nodeW = 180, gapX = 60;
const NS = "http://www.w3.org/2000/svg";

export function renderMindmap(host, { note }) {
  const collapsed = new Set();
  const scroller = h("div", { class: "mm-scroll", tabindex: "0", "aria-label": t("mindmap.aria") });
  host.append(h("p", { class: "hint mm-hint", text: t("mindmap.hint") }), scroller);

  // fits the node width to the available space, so the map needs no sideways scrolling
  function fit(depth) {
    const avail = scroller.clientWidth || 520;
    gapX = avail < 700 ? 36 : 60;
    nodeW = Math.max(128, Math.min(180, Math.floor((avail - PAD * 2 - 44 - depth * gapX) / (depth + 1))));
  }
  const depthOf = (n) => 1 + Math.max(0, ...((n.children || []).map(depthOf)));

  function layout() {
    fit(depthOf(note.data.root) - 1);
    let leaf = 0, maxDepth = 0;
    const nodes = [], links = [];
    const walk = (n, depth, path) => {
      const kids = Array.isArray(n.children) ? n.children : [];
      const isCol = kids.length > 0 && collapsed.has(path);
      const node = { n, depth, path, hasKids: kids.length > 0, isCol, x: depth * (nodeW + gapX) };
      maxDepth = Math.max(maxDepth, depth);
      const vis = isCol ? [] : kids.map((k, i) => walk(k, depth + 1, `${path}.${i}`));
      if (vis.length) { node.y = (vis[0].y + vis[vis.length - 1].y) / 2; vis.forEach((c) => links.push([node, c])); }
      else { node.y = leaf * ROW; leaf++; }
      nodes.push(node);
      return node;
    };
    walk(note.data.root, 0, "r");
    return { nodes, links, w: (maxDepth + 1) * nodeW + maxDepth * gapX + PAD * 2 + 12, hgt: Math.max(leaf, 1) * ROW + PAD * 2 };
  }

  function draw() {
    const { nodes, links, w, hgt } = layout();
    const box = h("div", { class: "mm", style: `width:${w}px;height:${hgt}px` });
    const svg = document.createElementNS(NS, "svg");
    svg.setAttribute("width", w); svg.setAttribute("height", hgt); svg.setAttribute("aria-hidden", "true");
    svg.classList.add("mm-links");
    for (const [a, b] of links) {
      const x1 = PAD + a.x + nodeW, y1 = PAD + a.y + ROW / 2, x2 = PAD + b.x, y2 = PAD + b.y + ROW / 2;
      const p = document.createElementNS(NS, "path");
      p.setAttribute("d", `M${x1} ${y1} C${x1 + gapX / 2} ${y1},${x2 - gapX / 2} ${y2},${x2} ${y2}`);
      svg.append(p);
    }
    box.append(svg);
    for (const nd of nodes) {
      const top = PAD + nd.y + (ROW - NODE_H) / 2;
      const left = PAD + nd.x;
      const title = String(nd.n.title || "");
      const el = h("button", {
        type: "button", class: `mm-node d${Math.min(nd.depth, 2)}`, style: `left:${left}px;top:${top}px;width:${nodeW}px;height:${NODE_H}px`,
        title: nd.n.source ? `${title} (${nd.n.source})` : title,
        onClick: () => emit("chat:send", { mode: "notebook", text: t("mindmap.explainTopic", { topic: title }) }),
      }, h("span", { text: title }));
      box.append(el);
      if (nd.hasKids) {
        const toggle = h("button", {
          type: "button", class: "mm-toggle", "aria-expanded": String(!nd.isCol), "aria-label": t(nd.isCol ? "mindmap.open" : "mindmap.collapse", { title }),
          style: `left:${left + nodeW - 11}px;top:${top + NODE_H / 2 - 11}px`,
          text: nd.isCol ? String(nd.n.children.length) : "−",
          onClick: (e) => {
            e.stopPropagation();
            nd.isCol ? collapsed.delete(nd.path) : collapsed.add(nd.path);
            const { scrollLeft, scrollTop } = scroller;
            draw();
            scroller.scrollLeft = scrollLeft; scroller.scrollTop = scrollTop;
          },
        });
        box.append(toggle);
      }
    }
    scroller.replaceChildren(box);
  }
  draw();
  // redraws when the panel changes width (full screen, collapsed panels)
  let lastW = 0;
  new ResizeObserver(() => { const w = scroller.clientWidth; if (w && Math.abs(w - lastW) > 8) { lastW = w; draw(); } }).observe(scroller);
}
