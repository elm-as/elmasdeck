<script lang="ts">
  import type { ConnectionProfile, DashboardTabSpec } from "../data-source/generated-types";
  import type { RunningProcess } from "../runner/runner-types";
  import { DEFAULT_ENABLED_MODULES, type EnabledModulesDto } from "../settings/settings-types";
  import AppIcon from "./AppIcon.svelte";
  import { getPrimaryWorkspaceSections } from "./navigation-catalog";
  import type { ActiveSection, SectionCounts } from "./navigation-types";

  interface Props {
    activeSection: ActiveSection;
    activeProjectId?: string | null;
    activeProjectTabId?: string;
    connections?: readonly ConnectionProfile[];
    projectTabsByConnection?: Readonly<Record<string, DashboardTabSpec[]>>;
    collapsed?: boolean;
    activeIncidentsCount?: number;
    counts: SectionCounts;
    runningProcesses: readonly RunningProcess[];
    enabledModules?: EnabledModulesDto;
    activeWorkspaceName?: string;
    activeWorkspacePath?: string;
    onSelectSection: (section: ActiveSection) => void;
    onSelectProject: (connectionId: string) => void;
    onSelectProjectTab?: (connectionId: string, tabId: string) => void;
    onOpenConnections: () => void;
    onOpenCommandPalette?: () => void;
    onFocusRunner: (projectId: string) => void;
    onStopRunner: (projectId: string) => void;
    onOpenWorkspaceSwitcher?: () => void;
  }

  let {
    activeSection,
    activeProjectId = null,
    activeProjectTabId = "overview",
    connections = [],
    projectTabsByConnection = {},
    collapsed = false,
    activeIncidentsCount = 0,
    counts,
    runningProcesses,
    enabledModules = DEFAULT_ENABLED_MODULES,
    activeWorkspaceName = "",
    activeWorkspacePath = "",
    onSelectSection,
    onSelectProject,
    onSelectProjectTab,
    onOpenConnections,
    onOpenCommandPalette,
    onFocusRunner,
    onStopRunner,
    onOpenWorkspaceSwitcher,
  }: Props = $props();

  let primarySections = $derived(getPrimaryWorkspaceSections(enabledModules));
  let workspaceTitle = $derived(activeWorkspaceName.trim() || "Workspace");
  let monogram = $derived(workspaceTitle.slice(0, 2).toUpperCase());
  let expandedProjects = $state<Record<string, boolean>>({});

  function isExpanded(connId: string): boolean {
    if (expandedProjects[connId] !== undefined) return expandedProjects[connId];
    return activeSection === "project" && activeProjectId === connId;
  }

  function toggleExpanded(connId: string, event: MouseEvent): void {
    event.stopPropagation();
    expandedProjects = { ...expandedProjects, [connId]: !isExpanded(connId) };
  }

  function resolveTabsForProject(connId: string): DashboardTabSpec[] {
    const base = projectTabsByConnection[connId] ?? [
      { id: "overview", label: "Vue d'ensemble", tables: [] },
    ];
    if (base.some((t) => t.id === "schema")) return base;
    return [...base, { id: "schema", label: "Schéma", tables: [] }];
  }

  function dotClass(status: ConnectionProfile["status"]): string {
    if (status === "connected") return "dot-ok";
    if (status === "error") return "dot-err";
    if (status === "tested") return "dot-warn";
    return "dot-idle";
  }
</script>

<aside class="sidebar" class:collapsed aria-label="Barre latérale Command Center">
  <div class="sidebar-top">
    <button
      type="button"
      class="workspace-switcher"
      title={activeWorkspacePath ? `${workspaceTitle} — ${activeWorkspacePath}` : workspaceTitle}
      onclick={() => onOpenWorkspaceSwitcher?.()}
    >
      <span class="ws-avatar tabular-nums">{monogram}</span>
      {#if !collapsed}
        <span class="ws-name">{workspaceTitle}</span>
        <AppIcon name="chevron-down" size={12} />
      {/if}
    </button>

    <button
      type="button"
      class="quick-search-btn"
      title="Rechercher ou exécuter une commande (Ctrl+K)"
      aria-label="Rechercher ou exécuter une commande"
      onclick={() => onOpenCommandPalette?.()}
    >
      <span class="qs-left">
        <AppIcon name="search" size={13} />
        {#if !collapsed}
          <span class="qs-placeholder">Rechercher…</span>
        {/if}
      </span>
      {#if !collapsed}
        <kbd class="qs-kbd tabular">Ctrl+K</kbd>
      {/if}
    </button>

    <div class="nav-scroll">
      <div class="section-group">
        <nav class="nav-list" aria-label="Navigation principale">
          {#each primarySections as section, index (section.id)}
            {@const hasAlert = section.id === "dev" && activeIncidentsCount > 0}
            <button
              type="button"
              class="nav-item"
              class:active={activeSection === section.id}
              aria-current={activeSection === section.id ? "page" : undefined}
              title={collapsed ? `${section.label} (Ctrl+${index + 1})` : undefined}
              onclick={() => onSelectSection(section.id)}
            >
              <span class="nav-left">
                <AppIcon name={section.icon} size={14} />
                {#if !collapsed}
                  <span class="nav-label">{section.label}</span>
                {/if}
              </span>
              {#if !collapsed}
                <span class="nav-right">
                  {#if hasAlert}
                    <span class="alert-dot" title={`${activeIncidentsCount} incident(s)`}></span>
                  {:else if section.id === "issues" && (counts.issues ?? 0) > 0}
                    <span class="count tabular-nums">{counts.issues}</span>
                  {:else if section.id === "docs" && (counts.docs ?? 0) > 0}
                    <span class="count tabular-nums">{counts.docs}</span>
                  {:else if section.id === "calendar" && (counts.calendar ?? 0) > 0}
                    <span class="count tabular-nums">{counts.calendar}</span>
                  {:else if section.id === "dev" && (counts.dev ?? 0) > 0}
                    <span class="count tabular-nums">{counts.dev}</span>
                  {/if}
                </span>
              {:else if hasAlert}
                <span class="collapsed-dot"></span>
              {/if}
            </button>
          {/each}
        </nav>
      </div>

      <div class="section-group">
        {#if !collapsed}
          <div class="group-caption-row">
            <span class="group-caption">Projets</span>
            <button
              type="button"
              class="caption-action"
              title="Gérer les connexions"
              aria-label="Gérer les connexions"
              onclick={onOpenConnections}
            >
              <AppIcon name="plus" size={12} />
            </button>
          </div>
        {/if}

        <nav class="nav-list" aria-label="Arborescence des projets">
          {#if connections.length === 0}
            <button
              type="button"
              class="nav-item muted-link"
              title={collapsed ? "Connecter un projet" : undefined}
              onclick={onOpenConnections}
            >
              <span class="nav-left">
                <AppIcon name="database" size={14} />
                {#if !collapsed}
                  <span class="nav-label">Connecter une BD…</span>
                {/if}
              </span>
            </button>
          {:else}
            {#each connections as conn (conn.id)}
              {@const isProjectActive = activeSection === "project" && activeProjectId === conn.id}
              {@const openTree = !collapsed && isExpanded(conn.id)}
              <div class="tree-node">
                <div class="tree-row" class:active={isProjectActive}>
                  {#if !collapsed}
                    <button
                      type="button"
                      class="tree-chev"
                      aria-label={openTree ? "Replier {conn.name}" : "Déplier {conn.name}"}
                      aria-expanded={openTree}
                      onclick={(e) => toggleExpanded(conn.id, e)}
                    >
                      <AppIcon name={openTree ? "chevron-down" : "chevron-right"} size={11} />
                    </button>
                  {/if}
                  <button
                    type="button"
                    class="tree-link"
                    aria-current={isProjectActive ? "page" : undefined}
                    title={collapsed ? conn.name : conn.hostSummary}
                    onclick={() => onSelectProject(conn.id)}
                  >
                    <span class="status-dot {dotClass(conn.status)}" aria-hidden="true"></span>
                    {#if !collapsed}
                      <span class="nav-label">{conn.name}</span>
                    {/if}
                  </button>
                </div>

                {#if openTree}
                  <ul class="tree-children">
                    {#each resolveTabsForProject(conn.id) as subTab (subTab.id)}
                      {@const subActive = isProjectActive && activeProjectTabId === subTab.id}
                      <li>
                        <button
                          type="button"
                          class="tree-sub-item"
                          class:active={subActive}
                          onclick={() =>
                            onSelectProjectTab
                              ? onSelectProjectTab(conn.id, subTab.id)
                              : onSelectProject(conn.id)}
                        >
                          {subTab.label}
                        </button>
                      </li>
                    {/each}
                  </ul>
                {/if}
              </div>
            {/each}
          {/if}
        </nav>
      </div>
    </div>
  </div>

  <div class="sidebar-footer">
    {#if runningProcesses.length > 0 && !collapsed}
      <ul class="runners">
        {#each runningProcesses as proc (proc.projectId)}
          <li class="runner-row">
            <button type="button" class="runner-link" onclick={() => onFocusRunner(proc.projectId)}>
              <span class="status-dot dot-ok"></span>
              <span class="runner-name mono">{proc.projectId}</span>
            </button>
            <button type="button" class="runner-stop" onclick={() => onStopRunner(proc.projectId)}>
              Stop
            </button>
          </li>
        {/each}
      </ul>
    {/if}

    <nav class="footer-nav" aria-label="Navigation secondaire">
      <button
        type="button"
        class="nav-item settings-btn"
        class:active={activeSection === "settings"}
        aria-current={activeSection === "settings" ? "page" : undefined}
        title={collapsed ? "Paramètres & Connexions" : undefined}
        onclick={() => onSelectSection("settings")}
      >
        <span class="nav-left">
          <AppIcon name="settings" size={14} />
          {#if !collapsed}
            <span class="nav-label">Paramètres / Connexions</span>
          {/if}
        </span>
      </button>
    </nav>
  </div>
</aside>

<style>
  .sidebar { width: 228px; background: var(--bg-sidebar); border-right: 1px solid var(--border); display: flex; flex-direction: column; justify-content: space-between; padding: 10px 8px; flex-shrink: 0; min-height: 0; overflow-x: hidden; transition: width var(--transition-base); }
  .sidebar.collapsed { width: 54px; padding: 10px 6px; }
  .sidebar-top { display: flex; flex-direction: column; min-height: 0; flex: 1; gap: 8px; }
  .workspace-switcher { width: 100%; height: 32px; padding: 0 7px; border-radius: 7px; border: 1px solid transparent; background: transparent; color: var(--text-secondary); display: flex; align-items: center; gap: 8px; text-align: left; cursor: pointer; transition: background-color var(--transition-fast), color var(--transition-fast); }
  .collapsed .workspace-switcher { justify-content: center; padding: 0; }
  .workspace-switcher:hover { background: var(--bg-hover); color: var(--text); }
  .ws-avatar { width: 20px; height: 20px; border-radius: 5px; background: var(--accent); color: var(--text-on-accent); font-size: 9.5px; font-weight: 700; display: inline-flex; align-items: center; justify-content: center; flex-shrink: 0; }
  .ws-name { flex: 1; font-size: 13px; font-weight: 600; color: var(--text); overflow: hidden; text-overflow: ellipsis; white-space: nowrap; }
  .quick-search-btn { width: 100%; height: 30px; padding: 0 8px; border-radius: 7px; border: 1px solid var(--border); background: var(--bg-input); color: var(--muted); display: flex; align-items: center; justify-content: space-between; gap: 6px; cursor: pointer; transition: border-color var(--transition-fast), color var(--transition-fast); }
  .collapsed .quick-search-btn { justify-content: center; padding: 0; }
  .quick-search-btn:hover { border-color: var(--border-strong); color: var(--text); }
  .qs-left { display: inline-flex; align-items: center; gap: 7px; min-width: 0; }
  .qs-placeholder { font-size: 12px; white-space: nowrap; overflow: hidden; text-overflow: ellipsis; }
  .qs-kbd { padding: 0 5px; border-radius: 4px; border: 1px solid var(--border); background: var(--surface-2); color: var(--muted); font-size: 10px; line-height: 1.5; }
  .nav-scroll { overflow-y: auto; overflow-x: hidden; min-height: 0; flex: 1; display: flex; flex-direction: column; gap: 16px; padding-top: 4px; }
  .section-group { display: flex; flex-direction: column; gap: 3px; }
  .group-caption-row { display: flex; align-items: center; justify-content: space-between; padding: 0 8px; }
  .group-caption { font-size: 11px; font-weight: 500; color: var(--muted); }
  .caption-action { width: 20px; height: 20px; border: none; border-radius: 5px; background: transparent; color: var(--muted); cursor: pointer; display: inline-flex; align-items: center; justify-content: center; }
  .caption-action:hover { background: var(--bg-hover); color: var(--text); }
  .nav-list { display: flex; flex-direction: column; gap: 2px; }
  .nav-item { position: relative; display: flex; align-items: center; justify-content: space-between; gap: 6px; height: 30px; padding: 0 8px; border-radius: 7px; border: none; background: transparent; color: var(--text-secondary); cursor: pointer; font-size: 13px; font-weight: 500; transition: background-color var(--transition-fast), color var(--transition-fast); }
  .collapsed .nav-item { justify-content: center; padding: 0; }
  .nav-left { display: inline-flex; align-items: center; gap: 8px; flex: 1; min-width: 0; }
  .collapsed .nav-left { flex: none; justify-content: center; }
  .nav-label { flex: 1; min-width: 0; text-align: left; overflow: hidden; text-overflow: ellipsis; white-space: nowrap; }
  .nav-right { display: inline-flex; align-items: center; gap: 5px; flex-shrink: 0; }
  .nav-item:hover { background: var(--bg-hover); color: var(--text); }
  .nav-item.active { background: var(--surface-2); color: var(--text); }
  .tree-node { display: flex; flex-direction: column; gap: 2px; }
  .tree-row { display: flex; align-items: center; height: 30px; border-radius: 7px; padding-right: 6px; color: var(--text-secondary); transition: background-color var(--transition-fast); }
  .collapsed .tree-row { justify-content: center; padding: 0; }
  .tree-row:hover { background: var(--bg-hover); color: var(--text); }
  .tree-row.active { background: var(--surface-2); color: var(--text); }
  .tree-chev { width: 22px; height: 26px; border: none; background: transparent; color: var(--muted); display: inline-flex; align-items: center; justify-content: center; cursor: pointer; flex-shrink: 0; }
  .tree-chev:hover { color: var(--text); }
  .tree-link { flex: 1; min-width: 0; height: 100%; border: none; background: transparent; color: inherit; display: flex; align-items: center; gap: 7px; padding: 0 4px 0 2px; font-size: 13px; font-weight: 500; cursor: pointer; text-align: left; }
  .collapsed .tree-link { flex: none; justify-content: center; padding: 0; }
  .tree-children { list-style: none; margin: 1px 0 4px 12px; padding: 0 0 0 10px; border-left: 1px solid var(--border); display: flex; flex-direction: column; gap: 1px; }
  .tree-sub-item { width: 100%; height: 26px; padding: 0 8px; border: none; border-radius: 6px; background: transparent; color: var(--muted); font-size: 12.5px; font-weight: 500; text-align: left; cursor: pointer; white-space: nowrap; overflow: hidden; text-overflow: ellipsis; }
  .tree-sub-item:hover { background: var(--bg-hover); color: var(--text); }
  .tree-sub-item.active { background: var(--surface-2); color: var(--text); }
  .muted-link { color: var(--muted); }
  .count { font-size: 11px; color: var(--muted); }
  .alert-dot { width: 6px; height: 6px; border-radius: 50%; background: var(--danger); }
  .collapsed-dot { position: absolute; top: 6px; right: 8px; width: 6px; height: 6px; border-radius: 50%; background: var(--danger); }
  .sidebar-footer { display: flex; flex-direction: column; gap: 6px; padding-top: 8px; border-top: 1px solid var(--border); }
  .runners { list-style: none; margin: 0; padding: 0; display: flex; flex-direction: column; gap: 3px; }
  .runner-row { display: flex; align-items: center; justify-content: space-between; padding: 4px 8px; border-radius: 6px; background: var(--surface); border: 1px solid var(--border); }
  .runner-link { display: flex; align-items: center; gap: 7px; min-width: 0; border: none; background: none; padding: 0; color: var(--text); cursor: pointer; }
  .runner-name { overflow: hidden; text-overflow: ellipsis; white-space: nowrap; font-size: 11.5px; }
  .runner-stop { border: none; background: none; color: var(--danger-text); font-size: 11px; cursor: pointer; }
  .footer-nav, .settings-btn { width: 100%; }
  .sidebar :global(svg) { pointer-events: none; }
</style>
