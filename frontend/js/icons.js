// Stroke icons, 20x20, they take the text color.
const P = {
  back: '<path d="M16 10H4.5M9.5 4.5 4 10l5.5 5.5"/>',
  chevL: '<path d="M12.5 4 6.5 10l6 6"/>',
  chevR: '<path d="m7.5 4 6 6-6 6"/>',
  sliders: '<path d="M3 5h8M15 5h2M3 10h2M9 10h8M3 15h8M15 15h2"/><circle cx="13" cy="5" r="2"/><circle cx="7" cy="10" r="2"/><circle cx="13" cy="15" r="2"/>',
  plus: '<path d="M10 4v12M4 10h12"/>',
  trash: '<path d="M4 6h12M8 6V4h4v2M6 6l.8 10h6.4L14 6"/>',
  copy: '<rect x="7" y="7" width="9" height="9" rx="1.5"/><path d="M13 7V5.5A1.5 1.5 0 0 0 11.5 4H5.5A1.5 1.5 0 0 0 4 5.5v6A1.5 1.5 0 0 0 5.5 13H7"/>',
  send: '<path d="M10 16V4M5 9l5-5 5 5"/>',
  stop: '<rect x="5.5" y="5.5" width="9" height="9" rx="1.5" fill="currentColor" stroke="none"/>',
  expand: '<path d="M12 3.5h4.5V8M8 16.5H3.5V12M16.5 3.5 11.5 8.5M3.5 16.5l5-5"/>',
  shrink: '<path d="M16 8h-4V4M4 12h4v4M12 8l4.5-4.5M8 12l-4.5 4.5"/>',
  close: '<path d="M5 5l10 10M15 5 5 15"/>',
  check: '<path d="m4.5 10.5 3.5 3.5 7.5-8"/>',
  note: '<path d="M5 3h6.5L16 7.5V17H5z"/><path d="M11.5 3v4.5H16"/>',
  edit: '<path d="M12.5 4.5l3 3L7 16H4v-3z"/><path d="M11 6l3 3"/>',
  search: '<circle cx="8.5" cy="8.5" r="4.5"/><path d="m12 12 4.5 4.5"/>',
  refresh: '<path d="M16 10a6 6 0 1 1-1.8-4.2M16 3.5v3.3h-3.3"/>',
  download: '<path d="M10 3.5v9M6 9l4 4 4-4M4 16.5h12"/>',
  file: '<path d="M5 3h6.5L16 7.5V17H5z"/><path d="M11.5 3v4.5H16M7.5 11h5M7.5 14h5"/>',
  paste: '<rect x="5" y="4.5" width="10" height="12" rx="1.5"/><path d="M8 4.5V3.5h4v1M7.5 9h5M7.5 12h3"/>',
  sun: '<circle cx="10" cy="10" r="3.4"/><path d="M10 2.5v1.8M10 15.7v1.8M2.5 10h1.8M15.7 10h1.8M4.7 4.7l1.3 1.3M14 14l1.3 1.3M4.7 15.3 6 14M14 6l1.3-1.3"/>',
  moon: '<path d="M16 12.2A6.5 6.5 0 0 1 7.8 4a6.5 6.5 0 1 0 8.2 8.2z"/>',
  link: '<path d="M8.5 11.5a3.2 3.2 0 0 0 4.6 0l2.6-2.6a3.2 3.2 0 0 0-4.6-4.6l-1 1"/><path d="M11.5 8.5a3.2 3.2 0 0 0-4.6 0l-2.6 2.6a3.2 3.2 0 0 0 4.6 4.6l1-1"/>',
  external: '<path d="M11 4h5v5M16 4l-7 7"/><path d="M14 11.5V15a1 1 0 0 1-1 1H5a1 1 0 0 1-1-1V7a1 1 0 0 1 1-1h3.5"/>',
  sparkle: '<path d="M10 3l1.6 4.4L16 9l-4.4 1.6L10 15l-1.6-4.4L4 9l4.4-1.6z"/><path d="M15.5 13.5l.6 1.4 1.4.6-1.4.6-.6 1.4-.6-1.4-1.4-.6 1.4-.6z"/>',
  plusMinus: '<path d="M5 10h10"/>',

  // Studio outputs
  briefing: '<rect x="4.5" y="3" width="11" height="14" rx="1.5"/><path d="M7.5 6.5h5M7.5 9.5h5M7.5 12.5h3"/>',
  compass: '<circle cx="10" cy="10" r="7"/><path d="m12.9 7.1-1.7 4.1-4.1 1.7 1.7-4.1z"/>',
  faq: '<path d="M4 5.5a2 2 0 0 1 2-2h8a2 2 0 0 1 2 2v6a2 2 0 0 1-2 2H9.5L6 16.5v-3a2 2 0 0 1-2-2z"/><path d="M8.4 7a1.7 1.7 0 1 1 2.3 1.6c-.5.2-.7.5-.7 1"/><path d="M10 11.4v.1"/>',
  timeline: '<path d="M2.5 10h15M5.5 8.2V4.5M10 11.8v3.7M14.5 8.2V4.5"/><circle cx="5.5" cy="10" r="1.7" fill="currentColor"/><circle cx="10" cy="10" r="1.7" fill="currentColor"/><circle cx="14.5" cy="10" r="1.7" fill="currentColor"/>',
  mindmap: '<circle cx="10" cy="10" r="2.4"/><circle cx="4" cy="4.5" r="1.6"/><circle cx="16" cy="4.5" r="1.6"/><circle cx="4" cy="15.5" r="1.6"/><circle cx="16" cy="15.5" r="1.6"/><path d="m5.2 5.6 3 2.7M14.8 5.6l-3 2.7M5.2 14.4l3-2.7M14.8 14.4l-3-2.7"/>',
  glossary: '<path d="m3 15 3.2-9.5L9.4 15M4.2 11.8h4"/><path d="M12 6.5h5M12 10h5M12 13.5h3.5"/>',
  mic: '<rect x="7.3" y="2.5" width="5.4" height="9" rx="2.7"/><path d="M4.5 9.5a5.5 5.5 0 0 0 11 0M10 15v2.5M7 17.5h6"/>',
  report: '<path d="M5 3h6.5L16 7.5V17H5z"/><path d="M11.5 3v4.5H16M8 14.5v-2.5M10.5 14.5V10M13 14.5V11.5"/>',
  cornell: '<rect x="3.5" y="3" width="13" height="14" rx="1.5"/><path d="M8 3v9.5M3.5 12.5h13M10.5 6.5h3.5M10.5 9.5h3.5M6 14.8h8"/>',
  worksheet: '<path d="M12.5 3.5h-7A1.5 1.5 0 0 0 4 5v10.5A1.5 1.5 0 0 0 5.5 17h9a1.5 1.5 0 0 0 1.5-1.5V10.5"/><path d="M7 8h3M7 11h4.5M7 14h5.5"/><path d="M15.6 2.9a1.2 1.2 0 0 1 1.7 1.7l-4.4 4.4-2.2.5.5-2.2z"/>',
  bulb: '<path d="M7.3 13.3c0-1.6-2.3-2.8-2.3-5.6a5 5 0 0 1 10 0c0 2.8-2.3 4-2.3 5.6z"/><path d="M7.7 15.6h4.6M8.6 17.8h2.8"/>',
  flashcards: '<rect x="2.5" y="7" width="11.5" height="8.5" rx="1.5"/><path d="M5.5 7V5.8A1.5 1.5 0 0 1 7 4.3h9A1.5 1.5 0 0 1 17.5 5.8v6.4a1.5 1.5 0 0 1-1.5 1.5H14M5.5 11.3h5.5"/>',
  quiz: '<circle cx="5" cy="4.5" r="1.8"/><circle cx="5" cy="10" r="1.8" fill="currentColor"/><circle cx="5" cy="15.5" r="1.8"/><path d="M9.5 4.5h7M9.5 10h7M9.5 15.5h7"/>',

  // auxiliary material kinds
  video: '<rect x="2.5" y="4.5" width="15" height="11" rx="2.2"/><path d="m8.5 7.6 4 2.4-4 2.4z"/>',
  globe: '<circle cx="10" cy="10" r="7"/><path d="M3 10h14M10 3c-2.2 2-3.2 4.4-3.2 7s1 5 3.2 7c2.2-2 3.2-4.4 3.2-7S12.2 5 10 3z"/>',
  article: '<path d="M3.5 4h10.5v11.5a1.5 1.5 0 0 0 1.5 1.5H5a1.5 1.5 0 0 1-1.5-1.5z"/><path d="M14 7.5h2.5v8a1.5 1.5 0 0 1-1.5 1.5M6.2 7.2h5.3M6.2 10.2h5.3M6.2 13.2h3.5"/>',
  book: '<path d="M10 5.5C8.5 4.3 6.4 3.8 3 4v11.5c3.4-.2 5.5.3 7 1.5 1.5-1.2 3.6-1.7 7-1.5V4c-3.4-.2-5.5.3-7 1.5zM10 5.5V17"/>',
  cap: '<path d="M10 4 2.5 7.5 10 11l7.5-3.5z"/><path d="M5.5 9.2v3.6c1.2 1.1 2.8 1.7 4.5 1.7s3.3-.6 4.5-1.7V9.2M17.5 7.5V12"/>',
  pencil: '<path d="M13.3 3.7a1.9 1.9 0 0 1 2.7 2.7L7 15.4l-3.6.9.9-3.6z"/><path d="m11.8 5.2 2.9 2.9"/>',
  wrench: '<path d="M12.6 3.2a4 4 0 0 0-4.5 5.4l-4.6 4.6a1.7 1.7 0 0 0 2.4 2.4l4.6-4.6a4 4 0 0 0 5.4-4.5l-2.3 2.3-2.4-.6-.6-2.4z"/>',

  // notebook subjects (the notebook's own icon)
  notebook: '<rect x="5" y="2.8" width="11.5" height="14.4" rx="1.5"/><path d="M3.5 6.3h3M3.5 10h3M3.5 13.7h3M9.3 6.8h4.4"/>',
  leaf: '<path d="M4.5 15.5C4 8.5 8.3 3.8 16.2 3.5c.6 7.8-3.6 12.6-10.6 12.5"/><path d="M3.5 17c2.3-4 5-6.8 8.5-9"/>',
  flask: '<path d="M7.5 2.8h5M8.5 2.8V8l-4.4 7.4a1.1 1.1 0 0 0 1 1.6h9.8a1.1 1.1 0 0 0 1-1.6L11.5 8V2.8M6.2 12.5h7.6"/>',
  atom: '<circle cx="10" cy="10" r="1.2" fill="currentColor"/><ellipse cx="10" cy="10" rx="7.5" ry="2.8"/><ellipse cx="10" cy="10" rx="7.5" ry="2.8" transform="rotate(60 10 10)"/><ellipse cx="10" cy="10" rx="7.5" ry="2.8" transform="rotate(120 10 10)"/>',
  math: '<path d="M6 3.5v5M3.5 6h5M11.5 6h5M3.8 11.8l4.4 4.4M8.2 11.8l-4.4 4.4M11.5 12.7h5M11.5 15.3h5"/>',
  code: '<path d="m6.5 6-4 4 4 4M13.5 6l4 4-4 4M11.5 4l-3 12"/>',
  landmark: '<path d="M10 2.8 3 6.3h14z"/><path d="M4.8 8.8v5.7M8.3 8.8v5.7M11.7 8.8v5.7M15.2 8.8v5.7M3 17h14"/>',
  palette: '<path d="M10 3a7 7 0 1 0 0 14c1.1 0 1.6-.8 1.3-1.7l-.3-.9c-.4-1.1.4-2.2 1.6-2.2H15a2 2 0 0 0 2-2.1C16.8 6.2 13.8 3 10 3z"/><circle cx="6.4" cy="9.6" r=".6" fill="currentColor"/><circle cx="8.8" cy="6.4" r=".6" fill="currentColor"/><circle cx="12.6" cy="6.8" r=".6" fill="currentColor"/>',
  music: '<path d="M8 15.2V4.6l8.5-1.6v10.6"/><circle cx="6" cy="15.2" r="2"/><circle cx="14.5" cy="13.6" r="2"/>',
  languages: '<path d="M3 4h8.5v6.3H7.2l-2.7 2.2v-2.2H3z"/><path d="M13.8 7.8H17v6.4h-1.5v2.3l-2.8-2.3H9.5v-1.8"/>',
  heart: '<path d="M10 16.5S3 12.6 3 7.7a3.6 3.6 0 0 1 7-1.4 3.6 3.6 0 0 1 7 1.4c0 4.9-7 8.8-7 8.8z"/><path d="M5.5 10.2h2l1.2-2 1.8 4 1.2-2h2.8"/>',
  scale: '<path d="M10 3v14M6.5 17h7M4 5.5h12"/><path d="M4 5.5 1.9 11a2.2 2.2 0 0 0 4.2 0zM16 5.5 13.9 11a2.2 2.2 0 0 0 4.2 0z"/>',
  chart: '<path d="M3 3.5v13h13.5"/><path d="m6 12.5 3.5-3.5 2.5 2.5 4.5-5"/><path d="M13.6 6.5h2.9v2.9"/>',
  planet: '<circle cx="10" cy="10" r="4.3"/><path d="M14 8.4c2.5-.8 4-.8 4.3-.1.5 1.3-3.2 3.7-8.1 5.2S1.3 15 .9 13.7c-.2-.7.9-1.6 3-2.5"/>',
  gear: '<circle cx="10" cy="10" r="2.4"/><circle cx="10" cy="10" r="5.4"/><path d="M10 2.5v2.1M10 15.4v2.1M2.5 10h2.1M15.4 10h2.1M4.7 4.7l1.5 1.5M13.8 13.8l1.5 1.5M4.7 15.3l1.5-1.5M13.8 6.2l1.5-1.5"/>',
};

/** Icons a notebook can have, in the order the picker shows them. The AI picks one for new notebooks. */
export const NOTEBOOK_ICONS = ["notebook", "book", "leaf", "flask", "atom", "math", "code", "globe", "landmark", "scale",
  "chart", "heart", "languages", "palette", "music", "planet", "gear", "bulb", "cap", "compass"];

// Notebooks from before 0.3.1 kept an emoji; this maps the common ones to an icon.
const FROM_EMOJI = [
  ["leaf", "🌱🌿🍃🧬🦠🌳🌲🌻🐾🦋"], ["flask", "🧪⚗🔬💧"], ["atom", "⚛🧲⚡"], ["math", "➗➕✖➖🔢📐📏🧮"],
  ["code", "💻🖥⌨🤖📱"], ["globe", "🌍🌎🌏🗺🌐🧭"], ["landmark", "🏛🏺⏳⌛📜🏰"], ["book", "📚📖✍📝🖋"],
  ["palette", "🎨🖌🖼🎭"], ["music", "🎵🎶🎸🎹🎻🎤🎧"], ["languages", "🗣💬🔤🔠"], ["heart", "❤🩺💊🏥🧠🫀"],
  ["scale", "⚖"], ["chart", "📈📊💰💵🏦💹"], ["planet", "🪐🔭🌌🚀⭐🌙"], ["gear", "⚙🔧🛠🏗🔩"],
  ["bulb", "💡"], ["cap", "🎓🏫"],
];

/** A notebook's icon name: its own `icon`, else one guessed from an old `emoji`, else "notebook". */
export function notebookIcon(nb) {
  if (NOTEBOOK_ICONS.includes(nb?.icon)) return nb.icon;
  return iconFromEmoji(nb?.emoji);
}

export function iconFromEmoji(emoji) {
  const ch = [...String(emoji || "").replace(/️/g, "")][0];
  if (!ch) return "notebook";
  return FROM_EMOJI.find(([, list]) => list.includes(ch))?.[0] || "notebook";
}
export function svg(name, size = 20) {
  return `<svg class="ico" viewBox="0 0 20 20" width="${size}" height="${size}" fill="none" stroke="currentColor" stroke-width="1.7" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true" focusable="false">${P[name] || ""}</svg>`;
}
