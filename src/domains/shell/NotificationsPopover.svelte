<script lang="ts">
  import { isTauri } from "@tauri-apps/api/core";
  import { hideAllEmbeddedViews } from "../embedded-view/embedded-view-service";
  import type { IncidentRecord } from "../infrastructure/infrastructure-types";
  import StatusBadge from "./StatusBadge.svelte";
  import AppIcon from "./AppIcon.svelte";

  interface Props {
    open: boolean;
    activeIncidents: readonly IncidentRecord[];
    resolvedCount: number;
    onClose: () => void;
    onOpenIncidentsView: () => void;
    onClearResolved: () => void;
  }

  let {
    open,
    activeIncidents,
    resolvedCount,
    onClose,
    onOpenIncidentsView,
    onClearResolved,
  }: Props = $props();

  $effect(() => {
    if (open && isTauri()) {
      void hideAllEmbeddedViews().catch(() => {});
    }
  });

  function formatTime(iso: string): string {
    const parsed = new Date(iso);
    if (Number.isNaN(parsed.getTime())) return "";
    return parsed.toLocaleTimeString("fr-FR", { hour: "2-digit", minute: "2-digit" });
  }
</script>

{#if open}
  <!-- svelte-ignore a11y_click_events_have_key_events -->
  <!-- svelte-ignore a11y_no_static_element_interactions -->
  <div class="notif-backdrop" onclick={onClose}>
    <div
      class="notif-popover"
      role="dialog"
      aria-modal="true"
      aria-label="Centre de notifications et incidents"
      tabindex="-1"
      onclick={(event) => event.stopPropagation()}
    >
      <header class="notif-head">
        <div class="notif-title-row">
          <AppIcon name="bell" size={14} />
          <h3>Notifications & Incidents</h3>
          <StatusBadge tone={activeIncidents.length > 0 ? "err" : "ok"} mono>
            {activeIncidents.length}
          </StatusBadge>
        </div>
        <button type="button" class="icon-btn" aria-label="Fermer" onclick={onClose}>
          <AppIcon name="close" size={13} />
        </button>
      </header>

      <div class="notif-body">
        {#if activeIncidents.length === 0}
          <div class="notif-ok">
            <span class="status-dot dot-ok"></span>
            <div>
              <div class="ok-title">Tous les systèmes répondent normalement</div>
              <div class="ok-sub">Aucun incident HTTP, réseau ou déploiement actif.</div>
            </div>
          </div>
        {:else}
          <ul class="incident-list">
            {#each activeIncidents.slice(0, 8) as item (item.id)}
              <li class="incident-row">
                <div class="incident-top">
                  <StatusBadge tone={item.severity === "critical" ? "err" : "warn"}>
                    {item.source}
                  </StatusBadge>
                  <span class="tabular incident-time">{formatTime(item.detectedAt)}</span>
                </div>
                <div class="incident-target tabular">{item.target}</div>
                <div class="incident-msg">{item.message}</div>
              </li>
            {/each}
          </ul>
        {/if}
      </div>

      <footer class="notif-foot">
        {#if resolvedCount > 0}
          <button type="button" class="btn btn-ghost btn-sm" onclick={onClearResolved}>
            Purger résolus ({resolvedCount})
          </button>
        {:else}
          <span class="foot-hint tabular">Journal temps réel</span>
        {/if}
        <button
          type="button"
          class="btn btn-soft btn-sm"
          onclick={() => {
            onClose();
            onOpenIncidentsView();
          }}
        >
          Ouvrir Infrastructure
        </button>
      </footer>
    </div>
  </div>
{/if}

<style>
  .notif-backdrop { position: fixed; inset: 0; z-index: 62; background: transparent; }
  .notif-popover { position: fixed; top: 48px; right: 16px; width: min(380px, calc(100vw - 32px)); max-height: 440px; background: var(--bg-surface); border: 1px solid var(--border-strong); border-radius: var(--radius-lg); box-shadow: var(--shadow-floating); display: flex; flex-direction: column; overflow: hidden; }
  .notif-head { padding: 10px 14px; border-bottom: 1px solid var(--border-hairline); display: flex; align-items: center; justify-content: space-between; }
  .notif-title-row { display: inline-flex; align-items: center; gap: 8px; }
  .notif-title-row h3 { margin: 0; font-size: 12.5px; font-weight: 600; }
  .notif-body { flex: 1; min-height: 0; overflow-y: auto; padding: 10px 12px; }
  .notif-ok { padding: 14px 12px; border-radius: var(--radius-md); background: var(--status-ok-dim); border: 1px solid var(--status-ok-border); display: flex; align-items: center; gap: 10px; }
  .ok-title { font-size: 12.5px; font-weight: 600; color: var(--text-primary); }
  .ok-sub { font-size: 11.5px; color: var(--text-secondary); margin-top: 2px; }
  .incident-list { list-style: none; margin: 0; padding: 0; display: flex; flex-direction: column; gap: 6px; }
  .incident-row { padding: 8px 10px; border-radius: var(--radius-sm); background: var(--bg-elevated); border: 1px solid var(--border-subtle); display: flex; flex-direction: column; gap: 3px; }
  .incident-top { display: flex; align-items: center; justify-content: space-between; gap: 8px; }
  .incident-time { font-size: 10.5px; color: var(--text-muted); }
  .incident-target { font-size: 12px; font-weight: 600; color: var(--text-primary); overflow: hidden; text-overflow: ellipsis; white-space: nowrap; }
  .incident-msg { font-size: 11.5px; color: var(--text-secondary); }
  .notif-foot { padding: 8px 12px; border-top: 1px solid var(--border-hairline); display: flex; align-items: center; justify-content: space-between; gap: 8px; background: var(--bg-sidebar); }
  .foot-hint { font-size: 11px; color: var(--text-muted); }
</style>
