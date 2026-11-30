import { isTauri } from "@tauri-apps/api/core";
import { closeEmbeddedView, hideAllEmbeddedViews } from "../embedded-view/embedded-view-service";
import {
  CONSOLES_STORAGE_KEY,
  type ConsoleGroupId,
  type ConsoleHistoryEntry,
  type ConsoleTab,
} from "./console-types";

interface PersistedConsolesState {
  tabs: ConsoleTab[];
  activeTabId: string | null;
  history: ConsoleHistoryEntry[];
}

function sanitizeViewSlug(raw: string): string {
  return raw.replace(/[^a-zA-Z0-9_-]/g, "-").slice(0, 28) || "tab";
}

/**
 * Normalizes user-typed console URLs (supports localhost:port, http://, and https://).
 */
export function normalizeConsoleUrl(input: string): string {
  const trimmed = input.trim();
  if (!trimmed) return "";
  if (/^https?:\/\//i.test(trimmed)) return trimmed;
  if (/^(localhost|\d{1,3}(?:\.\d{1,3}){3})(:\d+)?(\/.*)?$/i.test(trimmed)) {
    return `http://${trimmed}`;
  }
  return `https://${trimmed}`;
}

/**
 * Reactive session managing multi-tab embedded consoles, tab groups, per-tab history, and persistence.
 */
export class ConsoleTabsSession {
  tabs = $state<ConsoleTab[]>([]);
  activeTabId = $state<string | null>(null);
  showCatalog = $state(true);
  history = $state<ConsoleHistoryEntry[]>([]);

  activeTab = $derived(
    this.showCatalog
      ? null
      : (this.tabs.find((t) => t.id === this.activeTabId) ?? null),
  );

  constructor() {
    this.load();
  }

  load(): void {
    if (typeof localStorage === "undefined") return;
    try {
      const raw = localStorage.getItem(CONSOLES_STORAGE_KEY);
      if (!raw) return;
      const parsed = JSON.parse(raw) as Partial<PersistedConsolesState>;
      if (Array.isArray(parsed.tabs)) {
        this.tabs = parsed.tabs.slice(0, 14);
      }
      if (Array.isArray(parsed.history)) {
        this.history = parsed.history.slice(0, 40);
      }
      this.activeTabId = typeof parsed.activeTabId === "string" ? parsed.activeTabId : null;
      this.showCatalog = this.activeTabId === null || !this.tabs.some((t) => t.id === this.activeTabId);
    } catch {
      this.tabs = [];
      this.history = [];
    }
  }

  #persist(): void {
    if (typeof localStorage === "undefined") return;
    try {
      const payload: PersistedConsolesState = {
        tabs: this.tabs,
        activeTabId: this.showCatalog ? null : this.activeTabId,
        history: this.history.slice(0, 40),
      };
      localStorage.setItem(CONSOLES_STORAGE_KEY, JSON.stringify(payload));
    } catch {
      // Ignore storage write errors.
    }
  }

  #recordVisit(url: string, title: string, group: ConsoleGroupId): void {
    const entry: ConsoleHistoryEntry = {
      url,
      title,
      group,
      visitedAt: new Date().toISOString(),
    };
    const filtered = this.history.filter((h) => h.url !== url);
    this.history = [entry, ...filtered].slice(0, 40);
  }

  openOrFocusTab(params: { id?: string; title: string; url: string; group: ConsoleGroupId }): void {
    const normalizedUrl = normalizeConsoleUrl(params.url);
    if (!normalizedUrl) return;

    const existing = this.tabs.find(
      (t) => (params.id && t.id === params.id) || t.url === normalizedUrl,
    );
    if (existing) {
      this.activeTabId = existing.id;
      this.showCatalog = false;
      this.#recordVisit(existing.url, existing.title, existing.group);
      this.#persist();
      return;
    }

    const tabId = params.id ?? `tab-${Date.now().toString(36)}`;
    const viewId = `cns-${sanitizeViewSlug(tabId)}`;
    const created: ConsoleTab = {
      id: tabId,
      viewId,
      title: params.title || normalizedUrl.replace(/^https?:\/\//, ""),
      url: normalizedUrl,
      group: params.group,
      history: [normalizedUrl],
      historyIndex: 0,
    };
    this.tabs = [...this.tabs, created];
    this.activeTabId = created.id;
    this.showCatalog = false;
    this.#recordVisit(normalizedUrl, created.title, params.group);
    this.#persist();
  }

  selectTab(tabId: string): void {
    if (!this.tabs.some((t) => t.id === tabId)) return;
    this.activeTabId = tabId;
    this.showCatalog = false;
    this.#persist();
  }

  openCatalog(): void {
    this.showCatalog = true;
    if (isTauri()) void hideAllEmbeddedViews("main").catch(() => {});
    this.#persist();
  }

  closeTab(tabId: string): void {
    const closing = this.tabs.find((t) => t.id === tabId);
    if (!closing) return;
    if (isTauri()) {
      void closeEmbeddedView(closing.viewId, "main").catch(() => {});
    }
    const idx = this.tabs.findIndex((t) => t.id === tabId);
    const remaining = this.tabs.filter((t) => t.id !== tabId);
    this.tabs = remaining;
    if (this.activeTabId === tabId) {
      const fallback = remaining[Math.max(0, idx - 1)] ?? null;
      this.activeTabId = fallback?.id ?? null;
      this.showCatalog = fallback === null;
    }
    this.#persist();
  }

  navigateActiveTab(rawUrl: string): string | null {
    const current = this.activeTab;
    const normalized = normalizeConsoleUrl(rawUrl);
    if (!current || !normalized) return null;

    const head = current.history.slice(0, current.historyIndex + 1);
    const nextHistory = head[head.length - 1] === normalized ? head : [...head, normalized];
    const updated: ConsoleTab = {
      ...current,
      url: normalized,
      history: nextHistory,
      historyIndex: nextHistory.length - 1,
    };
    this.tabs = this.tabs.map((t) => (t.id === current.id ? updated : t));
    this.#recordVisit(normalized, updated.title, updated.group);
    this.#persist();
    return normalized;
  }

  stepHistory(delta: -1 | 1): string | null {
    const current = this.activeTab;
    if (!current) return null;
    const nextIdx = current.historyIndex + delta;
    if (nextIdx < 0 || nextIdx >= current.history.length) return null;
    const targetUrl = current.history[nextIdx];
    const updated: ConsoleTab = { ...current, url: targetUrl, historyIndex: nextIdx };
    this.tabs = this.tabs.map((t) => (t.id === current.id ? updated : t));
    this.#persist();
    return targetUrl;
  }

  clearHistory(): void {
    this.history = [];
    this.#persist();
  }

  closeAllTabs(): void {
    if (isTauri()) {
      for (const tab of this.tabs) {
        void closeEmbeddedView(tab.viewId, "main").catch(() => {});
      }
    }
    this.tabs = [];
    this.activeTabId = null;
    this.showCatalog = true;
    this.#persist();
  }
}
