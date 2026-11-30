// Injected into every embedded page. WebView2 wipes sessionStorage whenever ElmasDeck
// restarts, which logs out admin panels that keep their session there (e.g. NerdsBattle).
// We mirror sessionStorage into a localStorage key of the same origin and restore it on load.
// A logout on the site clears sessionStorage, which clears the mirror too.
(() => {
  if (window.top !== window) return;
  const MIRROR_KEY = "__elmasdeck_session_mirror__";
  let local;
  let session;
  try {
    local = window.localStorage;
    session = window.sessionStorage;
  } catch {
    return;
  }

  try {
    const saved = local.getItem(MIRROR_KEY);
    if (saved && session.length === 0) {
      const entries = JSON.parse(saved);
      for (const key of Object.keys(entries)) session.setItem(key, entries[key]);
    }
  } catch {
    local.removeItem(MIRROR_KEY);
  }

  const snapshot = () => {
    try {
      const data = {};
      for (let i = 0; i < session.length; i += 1) {
        const key = session.key(i);
        if (key !== null) data[key] = session.getItem(key);
      }
      local.setItem(MIRROR_KEY, JSON.stringify(data));
    } catch {
      // Quota or privacy errors: the mirror is best effort only.
    }
  };

  const proto = Storage.prototype;
  for (const method of ["setItem", "removeItem", "clear"]) {
    const original = proto[method];
    proto[method] = function (...args) {
      const result = original.apply(this, args);
      if (this === session) snapshot();
      return result;
    };
  }
  window.addEventListener("pagehide", snapshot);
})();
