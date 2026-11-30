<script lang="ts">
  import { PROVIDER_META, saveCloudApiKey } from "./cloud-service";
  import type { CloudProviderId, ProviderConnection } from "./cloud-types";

  interface Props {
    providers: readonly ProviderConnection[];
    onSaved: (message: string) => void;
    onError: (message: string) => void;
  }

  let { providers, onSaved, onError }: Props = $props();

  const IDS: CloudProviderId[] = ["render", "railway", "supabase", "vercel"];

  let drafts = $state<Record<CloudProviderId, string>>({
    render: "",
    railway: "",
    supabase: "",
    vercel: "",
  });
  let saving = $state<CloudProviderId | null>(null);

  function stateOf(id: CloudProviderId): ProviderConnection | null {
    return providers.find((p) => p.provider === id) ?? null;
  }

  async function handleSave(id: CloudProviderId) {
    saving = id;
    try {
      await saveCloudApiKey(id, drafts[id]);
      drafts = { ...drafts, [id]: "" };
      onSaved(`${PROVIDER_META[id].label} mis à jour.`);
    } catch (err) {
      onError(err instanceof Error ? err.message : String(err));
    } finally {
      saving = null;
    }
  }
</script>

<div class="keys-drawer">
  {#each IDS as id (id)}
    {@const conn = stateOf(id)}
    <form
      class="key-row"
      onsubmit={(e) => {
        e.preventDefault();
        void handleSave(id);
      }}
    >
      <div class="key-label">
        <span class="status-dot {conn?.configured ? (conn.error ? 'dot-err' : 'dot-ok') : 'dot-idle'}"></span>
        <span>{PROVIDER_META[id].label}</span>
        {#if conn?.error}
          <span class="err-tag">{conn.error}</span>
        {/if}
      </div>
      <input
        type="password"
        class="key-input tabular"
        bind:value={drafts[id]}
        placeholder={conn?.configured ? "•••••••• (remplacer)" : PROVIDER_META[id].placeholder}
      />
      <button type="submit" class="btn btn-soft" disabled={saving === id}>
        {saving === id ? "…" : "OK"}
      </button>
    </form>
  {/each}
</div>

<style>
  .keys-drawer {
    padding: 12px 18px;
    background: var(--bg-sidebar);
    border-bottom: 1px solid var(--border-hairline);
    display: grid;
    grid-template-columns: repeat(2, minmax(0, 1fr));
    gap: 10px 16px;
  }

  .key-row {
    display: grid;
    grid-template-columns: 110px 1fr auto;
    align-items: center;
    gap: 8px;
  }

  .key-label {
    display: inline-flex;
    align-items: center;
    gap: 7px;
    font-size: 12px;
    font-weight: 500;
  }

  .err-tag {
    color: var(--status-err-text);
    font-size: 10.5px;
  }

  .key-input {
    padding: 5px 9px;
    background: var(--bg-input);
    border: 1px solid var(--border-hairline);
    border-radius: var(--radius-sm);
    outline: none;
    min-width: 0;
  }

  .key-input:focus {
    border-color: var(--accent);
  }
</style>
