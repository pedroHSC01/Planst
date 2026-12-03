// Loaded before the CSS paints (classic script in <head>) so the wrong theme never flashes.
// Sets on <html>: data-theme (light | dark), data-palette, data-size and data-reading.
// Saved preferences: mode "dark" (default), "light" or "system"; palette, text size and reading font.
(function () {
  var KEY = "planst-theme";
  var OLD_KEY = "estudario-tema"; // key used before the app was renamed
  var OLD_VALUES = { escuro: "dark", claro: "light", sistema: "system" }; // legacy values
  var PREFS = ["light", "dark", "system"];
  var OPTIONS = {
    palette: { key: "planst-palette", values: ["notebook", "forest", "sepia", "ocean", "amethyst", "contrast"], fallback: "notebook" },
    size: { key: "planst-text-size", values: ["small", "medium", "large"], fallback: "medium" },
    reading: { key: "planst-reading-font", values: ["serif", "sans"], fallback: "serif" },
  };
  var mq = window.matchMedia("(prefers-color-scheme: dark)");

  function read(key) {
    try { return localStorage.getItem(key); } catch (e) { return null; }
  }
  function pref() {
    var v = read(KEY);
    if (v == null) {
      var old = read(OLD_KEY);
      if (old != null) {
        v = OLD_VALUES[old] || old;
        try { if (PREFS.indexOf(v) >= 0) localStorage.setItem(KEY, v); } catch (e) { /* no storage */ }
      }
    }
    return PREFS.indexOf(v) >= 0 ? v : "dark";
  }
  function option(name) {
    var o = OPTIONS[name];
    var v = read(o.key);
    return o.values.indexOf(v) >= 0 ? v : o.fallback;
  }
  function apply() {
    var p = pref();
    var root = document.documentElement;
    root.dataset.theme = p === "dark" || (p === "system" && mq.matches) ? "dark" : "light";
    root.dataset.palette = option("palette");
    root.dataset.size = option("size");
    root.dataset.reading = option("reading");
  }
  apply();
  mq.addEventListener("change", apply);
  window.__planstTheme = { KEY: KEY, OPTIONS: OPTIONS, pref: pref, option: option, apply: apply };
})();
