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
};
export function svg(name, size = 20) {
  return `<svg class="ico" viewBox="0 0 20 20" width="${size}" height="${size}" fill="none" stroke="currentColor" stroke-width="1.7" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true" focusable="false">${P[name] || ""}</svg>`;
}
