function buildInjectedRuntime(initialState) {
  const callbacks = new Map();
  const eventListeners = new Map();
  let nextCallbackId = 1;
  let nextEventId = 1;
  const STORAGE_KEY = "__ELMAS_E2E_PERSISTED_SETTINGS__";

  const clone = (val) => (val === undefined ? undefined : JSON.parse(JSON.stringify(val)));
  const state = clone(initialState);
  const ipcCalls = [];
  const windowState = {
    isMaximized: Boolean(state.window?.isMaximized),
    minimizedCount: 0,
    closedCount: 0,
    startDraggingCount: 0,
  };

  try {
    const persisted = window.localStorage.getItem(STORAGE_KEY);
    if (persisted) state.settings = JSON.parse(persisted);
  } catch {
    // Ignore storage access failures on non-HTTP origins.
  }

  const sleep = (ms) => new Promise((resolve) => setTimeout(resolve, ms));
  let scanWaiters = [];

  function releaseScan() {
    state.holdScan = false;
    const waiters = scanWaiters;
    scanWaiters = [];
    for (const resolve of waiters) resolve();
  }

  function invokeCallback(id, payload) {
    const entry = callbacks.get(id);
    if (!entry) return;
    if (entry.once) callbacks.delete(id);
    entry.callback(payload);
  }

  function emitEvent(eventName, payload) {
    const ids = eventListeners.get(eventName) || [];
    for (const item of ids) {
      invokeCallback(item.handlerId, { event: eventName, id: item.eventId, payload });
    }
  }

  function handleWindowCommand(cmd) {
    if (cmd === "plugin:window|minimize") {
      windowState.minimizedCount += 1;
      return null;
    }
    if (cmd === "plugin:window|toggle_maximize") {
      windowState.isMaximized = !windowState.isMaximized;
      return null;
    }
    if (cmd === "plugin:window|maximize") {
      windowState.isMaximized = true;
      return null;
    }
    if (cmd === "plugin:window|unmaximize") {
      windowState.isMaximized = false;
      return null;
    }
    if (cmd === "plugin:window|is_maximized") return windowState.isMaximized;
    if (cmd === "plugin:window|close") {
      windowState.closedCount += 1;
      return null;
    }
    if (cmd === "plugin:window|start_dragging") {
      windowState.startDraggingCount += 1;
      return null;
    }
    return null;
  }

  function handleEventCommand(cmd, args) {
    if (cmd === "plugin:event|listen") {
      const eventId = nextEventId++;
      const list = eventListeners.get(args.event) || [];
      list.push({ eventId, handlerId: args.handler });
      eventListeners.set(args.event, list);
      return eventId;
    }
    if (cmd === "plugin:event|unlisten") {
      const list = eventListeners.get(args.event) || [];
      eventListeners.set(
        args.event,
        list.filter((item) => item.eventId !== args.eventId),
      );
      return null;
    }
    if (cmd === "plugin:event|emit" || cmd === "plugin:event|emit_to") {
      emitEvent(args.event, args.payload);
      return null;
    }
    return null;
  }

  async function handleWorkspaceScan(args) {
    if (state.holdScan) {
      await new Promise((resolve) => {
        scanWaiters.push(resolve);
        setTimeout(resolve, 10000);
      });
    }
    const delayMs = Number(state.scanDelayMs || 0);
    if (delayMs > 0) await sleep(delayMs);
    const rootPath = args?.rootPath ?? args?.root_path ?? null;
    if (!rootPath || !String(rootPath).trim()) {
      throw new Error("Aucun dossier workspace configuré.");
    }
    const invalidRoots = state.invalidRoots || [];
    if (invalidRoots.includes(rootPath)) {
      throw new Error(`Dossier introuvable: ${rootPath}`);
    }
    const byRoot = state.projectsByRoot || {};
    return clone(byRoot[rootPath] ?? state.projects ?? []);
  }

  function handleMediaCommand(args) {
    const action = String(args?.action || "").trim();
    const valid = ["play_pause", "next", "previous", "prev"];
    if (!valid.includes(action)) {
      throw new Error(`Commande média inconnue : ${action}`);
    }
    if (action === "play_pause" && state.nowPlaying?.active) {
      state.nowPlaying.status = state.nowPlaying.status === "Playing" ? "Paused" : "Playing";
    }
    if (action === "next" && state.nextTrackTitle && state.nowPlaying?.active) {
      state.nowPlaying.title = state.nextTrackTitle;
    }
    return null;
  }

  const APP_HANDLERS = {
    load_app_settings: () => clone(state.settings),
    save_app_settings: (args) => {
      state.settings = clone(args?.settings ?? args);
      try {
        window.localStorage.setItem(STORAGE_KEY, JSON.stringify(state.settings));
      } catch {
        // Ignore storage errors.
      }
      return null;
    },
    pick_workspace_folder: () => state.pickFolderResult ?? null,
    detect_installed_ides: () => clone(state.ides ?? []),
    scan_workspace_projects: handleWorkspaceScan,
    fetch_netlify_overview: () => clone(state.netlifyOverview),
    fetch_netlify_deploys: () => clone(state.netlifyDeploys ?? []),
    trigger_netlify_build: () => ({ id: "deploy-triggered", state: "building" }),
    fetch_cloud_overview: () => clone(state.cloudOverview),
    save_cloud_api_key: () => null,
    trigger_render_deploy: () => null,
    check_sites_health: () => clone(state.healthChecks ?? []),
    list_active_ports: () => clone(state.activePorts ?? []),
    probe_admin_urls: () => clone(state.adminProbes ?? []),
    open_admin_window: () => null,
    fetch_now_playing: () => clone(state.nowPlaying),
    send_media_command: handleMediaCommand,
    set_audio_spectrum_active: () => null,
    spotify_status: () => clone(state.spotifyStatus),
    spotify_playback: () => clone(state.spotifyPlayback ?? null),
    spotify_playlists: () => [],
    spotify_saved_tracks: () => [],
    spotify_search: () => [],
    spotify_queue: () => [],
    spotify_devices: () => [],
    spotify_player_action: () => null,
    load_studio_data: () => clone(state.studioData ?? { projects: {} }),
    save_project_meta: (args) => {
      state.studioData = state.studioData || { projects: {} };
      if (args?.projectId) state.studioData.projects[args.projectId] = clone(args.meta);
      return null;
    },
    git_repo_status: () => clone(state.gitStatus),
    git_commit_and_push: () => ({ ok: true, message: "Pushed" }),
    git_publish_repo: () => ({ ok: true, message: "Published" }),
    start_project_runner: (args) => {
      const entry = { projectId: args.projectId, pid: 4242, command: args.command || "pnpm dev" };
      state.runningProjects = [...(state.runningProjects || []), entry];
      return clone(entry);
    },
    stop_project_runner: (args) => {
      state.runningProjects = (state.runningProjects || []).filter((p) => p.projectId !== args.projectId);
      return null;
    },
    list_running_projects: () => clone(state.runningProjects ?? []),
    open_project_folder: () => null,
    open_project_in_ide: () => null,
    mount_embedded_view: () => null,
    resize_embedded_view: () => null,
    navigate_embedded_view: () => null,
    hide_all_embedded_views: () => null,
    close_embedded_view: () => null,
    "plugin:opener|open_url": () => null,
  };

  window.isTauri = true;
  window.__TAURI_EVENT_PLUGIN_INTERNALS__ = {
    unregisterListener(eventName, eventId) {
      const list = eventListeners.get(eventName) || [];
      eventListeners.set(
        eventName,
        list.filter((item) => item.eventId !== eventId),
      );
    },
  };

  window.__TAURI_INTERNALS__ = {
    metadata: {
      currentWindow: { label: "main" },
      currentWebview: { label: "main", windowLabel: "main" },
    },
    convertFileSrc(filePath) {
      return filePath;
    },
    transformCallback(callback, once = false) {
      const id = nextCallbackId++;
      callbacks.set(id, { callback, once });
      return id;
    },
    unregisterCallback(id) {
      callbacks.delete(id);
    },
    async invoke(cmd, args = {}) {
      ipcCalls.push({ cmd, args: clone(args), ts: Date.now() });
      if (cmd.startsWith("plugin:window|")) return handleWindowCommand(cmd);
      if (cmd.startsWith("plugin:event|")) return handleEventCommand(cmd, args);
      const handler = APP_HANDLERS[cmd];
      if (!handler) return null;
      return handler(args);
    },
  };

  window.__ELMAS_E2E__ = {
    getIpcCalls: () => clone(ipcCalls),
    clearIpcCalls: () => {
      ipcCalls.length = 0;
    },
    setMockState: (patch) => Object.assign(state, clone(patch)),
    releaseScan,
    emitTauriEvent: (eventName, payload) => emitEvent(eventName, payload),
    getWindowState: () => clone(windowState),
    getPersistedSettings: () => clone(state.settings),
  };
}

/**
 * Serializes the Tauri runtime mock as a pre-boot `Page.addScriptToEvaluateOnNewDocument` script.
 */
export function buildTauriInitScript(initialState) {
  return `(${buildInjectedRuntime.toString()})(${JSON.stringify(initialState)});`;
}
