// updates.js: looks for a new Planst version, downloads it in the background and offers a restart.
// The work is done in Rust (src-tauri/src/updater.rs); only the AppImage can update itself.
import { invoke } from "./api.js";
import { state } from "./store.js";
import { toast } from "./util.js";
import { t } from "./i18n.js";

const FIRST_CHECK_MS = 8_000;            // let the app finish starting first
const CHECK_EVERY_MS = 6 * 60 * 60_000;  // then every 6 hours while it stays open

let busy = false;
let installed = null; // version already downloaded and installed, waiting for a restart

export async function appInfo() {
  try { return await invoke("app_info"); } catch { return { version: "?", updatable: false }; }
}

/** Starts the automatic checks (AppImage only, and only when Settings › Updates allows it). */
export async function initUpdates() {
  const info = await appInfo();
  if (!info.updatable) return;
  const auto = () => state.settings?.autoUpdate !== false;
  setTimeout(() => { if (auto()) checkAndInstall({ quiet: true }); }, FIRST_CHECK_MS);
  setInterval(() => { if (auto()) checkAndInstall({ quiet: true }); }, CHECK_EVERY_MS);
}

/**
 * Checks for a new version and, when there is one, downloads and installs it, then shows a
 * banner with a restart button. `quiet` hides "up to date" and network errors (automatic checks).
 * Returns "installed", "current", "busy" or "error".
 */
export async function checkAndInstall({ quiet = false } = {}) {
  if (installed) { showRestart(installed); return "installed"; }
  if (busy) return "busy";
  busy = true;
  try {
    const update = await invoke("update_check");
    if (!update) {
      if (!quiet) toast(t("updates.current"));
      return "current";
    }
    toast(t("updates.downloading", { version: update.version }));
    await invoke("update_download");
    installed = update.version;
    showRestart(installed);
    return "installed";
  } catch (e) {
    if (!quiet) toast(String(e), { error: true });
    else console.warn("updates:", e);
    return "error";
  } finally {
    busy = false;
  }
}

function showRestart(version) {
  toast(t("updates.ready", { version }), {
    persistent: true,
    action: { label: t("updates.restart"), onClick: () => invoke("app_restart") },
  });
}
