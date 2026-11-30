<script lang="ts">
  import type { RunnerLogLine, RunningProcess } from "./runner-types";

  interface Props {
    activeProjectId: string | null;
    runningProcesses: readonly RunningProcess[];
    logsByProject: ReadonlyMap<string, readonly RunnerLogLine[]>;
    onSelectTab: (projectId: string) => void;
    onStopProcess: (projectId: string) => void;
    onClearLogs: (projectId: string) => void;
    onClose: () => void;
  }

  let {
    activeProjectId,
    runningProcesses,
    logsByProject,
    onSelectTab,
    onStopProcess,
    onClearLogs,
    onClose,
  }: Props = $props();

  let projectTabs = $derived(
    Array.from(
      new Set([
        ...runningProcesses.map((p) => p.projectId),
        ...Array.from(logsByProject.keys()),
      ]),
    ),
  );

  let currentId = $derived(activeProjectId ?? projectTabs[0] ?? null);
  let currentLogs = $derived(currentId ? (logsByProject.get(currentId) ?? []) : []);
  let currentRunning = $derived(
    currentId ? runningProcesses.some((p) => p.projectId === currentId) : false,
  );
</script>

{#if currentId}
  <section class="console-drawer">
    <header class="console-head">
      <div class="tabs">
        {#each projectTabs as tabId (tabId)}
          {@const isAlive = runningProcesses.some((p) => p.projectId === tabId)}
          <button
            type="button"
            class="tab-btn"
            class:active={tabId === currentId}
            onclick={() => onSelectTab(tabId)}
          >
            <span class="status-dot {isAlive ? 'dot-ok' : 'dot-idle'}"></span>
            <span class="tabular">{tabId}</span>
          </button>
        {/each}
      </div>

      <div class="console-actions">
        {#if currentRunning}
          <button
            type="button"
            class="btn btn-danger"
            onclick={() => onStopProcess(currentId)}
          >
            Arrêter
          </button>
        {/if}
        <button type="button" class="btn btn-ghost" onclick={() => onClearLogs(currentId)}>
          Effacer
        </button>
        <button type="button" class="btn btn-ghost" onclick={onClose}>Masquer</button>
      </div>
    </header>

    <div class="console-body tabular">
      {#if currentLogs.length === 0}
        <div class="log-empty">En attente de sortie pour {currentId}...</div>
      {:else}
        {#each currentLogs as entry, idx (idx)}
          <div class="log-line" class:stderr={entry.stream === "stderr"}>
            <span class="log-time">{entry.timestamp}</span>
            <span class="log-text">{entry.line}</span>
          </div>
        {/each}
      {/if}
    </div>
  </section>
{/if}

<style>
  .console-drawer {
    height: 220px;
    border-top: 1px solid var(--border-strong);
    background: var(--bg-terminal);
    display: flex;
    flex-direction: column;
    flex-shrink: 0;
  }

  .console-head {
    padding: 6px 12px;
    background: var(--bg-surface);
    border-bottom: 1px solid var(--border-subtle);
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 10px;
  }

  .tabs {
    display: flex;
    align-items: center;
    gap: 4px;
    overflow-x: auto;
  }

  .tab-btn {
    display: inline-flex;
    align-items: center;
    gap: 6px;
    padding: 4px 9px;
    border-radius: 3px;
    border: 1px solid transparent;
    background: transparent;
    color: var(--text-secondary);
    cursor: pointer;
    font-size: 12px;
  }

  .tab-btn.active {
    background: var(--bg-elevated);
    border-color: var(--border-strong);
    color: var(--text-primary);
  }

  .console-actions {
    display: flex;
    align-items: center;
    gap: 6px;
  }

  .console-body {
    flex: 1;
    overflow-y: auto;
    padding: 8px 12px;
    font-size: 11.5px;
    line-height: 1.5;
  }

  .log-line {
    display: flex;
    gap: 10px;
    white-space: pre-wrap;
    word-break: break-word;
  }

  .log-line.stderr .log-text {
    color: var(--status-err-text);
  }

  .log-time {
    color: var(--text-muted);
    flex-shrink: 0;
  }

  .log-empty {
    color: var(--text-muted);
  }
</style>
