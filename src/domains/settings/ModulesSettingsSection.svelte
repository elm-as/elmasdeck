<script lang="ts">
  import AppIcon from "../shell/AppIcon.svelte";
  import type { SettingsSession } from "./settings-session.svelte";
  import { TOGGLEABLE_MODULES_META } from "./settings-types";

  interface Props {
    session: SettingsSession;
  }

  let { session }: Props = $props();
</script>

<section class="settings-section" aria-labelledby="modules-section-title">
  <div class="section-head">
    <div>
      <h3 id="modules-section-title">Modules & Intégrations</h3>
      <p class="section-desc">
        Masquez les modules inutilisés de la barre latérale, de la vue d'ensemble et de Ctrl+K.
      </p>
    </div>
  </div>

  <div class="modules-list">
    {#each TOGGLEABLE_MODULES_META as mod (mod.id)}
      {@const enabled = session.enabledModules[mod.id]}
      <div class="module-row">
        <div class="module-meta">
          <span class="module-icon" class:enabled>
            <AppIcon name={mod.icon} size={15} />
          </span>
          <div class="module-text">
            <span class="module-label">{mod.label}</span>
            <span class="module-desc">{mod.description}</span>
          </div>
        </div>
        <button
          type="button"
          class="switch"
          class:on={enabled}
          role="switch"
          aria-checked={enabled}
          aria-label={`Activer ${mod.label}`}
          onclick={() => void session.toggleModule(mod.id)}
        >
          <span class="thumb"></span>
        </button>
      </div>
    {/each}
  </div>
</section>

<style>
  .settings-section { display: flex; flex-direction: column; gap: 10px; }
  .section-head h3 { margin: 0; font-size: 13.5px; font-weight: 600; color: var(--text-primary); }
  .section-desc { margin: 2px 0 0; font-size: 12px; color: var(--text-muted); }
  .modules-list { display: flex; flex-direction: column; gap: 6px; }
  .module-row { display: flex; align-items: center; justify-content: space-between; gap: 12px; padding: 9px 11px; border-radius: var(--radius-sm); background: var(--bg-input); border: 1px solid var(--border-hairline); }
  .module-meta { display: flex; align-items: center; gap: 10px; min-width: 0; }
  .module-icon { width: 30px; height: 30px; border-radius: var(--radius-sm); background: var(--bg-subtle); border: 1px solid var(--border-hairline); color: var(--text-muted); display: inline-flex; align-items: center; justify-content: center; flex-shrink: 0; }
  .module-icon.enabled { background: var(--accent-dim); border-color: var(--accent-border); color: var(--accent-text); }
  .module-text { display: flex; flex-direction: column; min-width: 0; gap: 1px; }
  .module-label { font-size: 12.5px; font-weight: 600; color: var(--text-primary); }
  .module-desc { font-size: 11.5px; color: var(--text-muted); }
  .switch { width: 38px; height: 22px; padding: 2px; border-radius: 999px; border: 1px solid var(--border-strong); background: var(--bg-subtle); cursor: pointer; display: inline-flex; align-items: center; flex-shrink: 0; transition: background-color 0.14s ease, border-color 0.14s ease; }
  .switch.on { background: var(--accent); border-color: var(--accent-border); }
  .thumb { width: 16px; height: 16px; border-radius: 50%; background: var(--text-primary); transition: transform 0.14s ease; }
  .switch.on .thumb { transform: translateX(16px); background: var(--text-on-accent); }
</style>
