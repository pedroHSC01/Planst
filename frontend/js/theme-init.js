// Loaded before the CSS paints (classic script in <head>) so the light theme never flashes.
// Saved preference: "dark" (default), "light" or "system".
(function () {
  var KEY = "planst-theme";
  var OLD_KEY = "estudario-tema"; // key used before the app was renamed
  var OLD_VALUES = { escuro: "dark", claro: "light", sistema: "system" }; // legacy values
  var PREFS = ["light", "dark", "system"];
  var mq = window.matchMedia("(prefers-color-scheme: dark)");

  function pref() {
    try {
      var v = localStorage.getItem(KEY);
      if (v == null) {
        var old = localStorage.getItem(OLD_KEY);
        if (old != null) {
          v = OLD_VALUES[old] || old;
          if (PREFS.indexOf(v) >= 0) localStorage.setItem(KEY, v);
        }
      }
      return PREFS.indexOf(v) >= 0 ? v : "dark";
    } catch (e) { return "dark"; }
  }
  function apply() {
    var p = pref();
    var dark = p === "dark" || (p === "system" && mq.matches);
    document.documentElement.dataset.theme = dark ? "dark" : "light";
  }
  apply();
  mq.addEventListener("change", apply);
  window.__planstTheme = { KEY: KEY, pref: pref, apply: apply };
})();
