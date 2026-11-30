<script lang="ts">
  import Badge from "../design-system/Badge.svelte";
  import AppIcon from "../shell/AppIcon.svelte";
  import type { DocPageDetail, DocPageSummary, UpdateDocPageInput } from "./generated-types";

  interface Props {
    page: DocPageDetail["page"];
    breadcrumb: readonly DocPageSummary[];
    projectOptions: readonly string[];
    saving?: boolean;
    isDirty?: boolean;
    onSelectPage: (pageId: string) => void;
    onUpdatePage: (input: UpdateDocPageInput) => Promise<void>;
    onCopyMarkdown: () => Promise<void>;
    onDeletePage: (pageId: string) => Promise<void>;
  }

  let {
    page,
    breadcrumb,
    projectOptions,
    saving = false,
    isDirty = false,
    onSelectPage,
    onUpdatePage,
    onCopyMarkdown,
    onDeletePage,
  }: Props = $props();

  let confirmDelete = $state(false);
</script>

<header class="editor-bar">
  <nav class="crumbs" aria-label="Fil d'Ariane">
    <span class="crumb-root">{page.projectKey}</span>
    {#each breadcrumb as crumb (crumb.id)}
      <span class="crumb-sep">/</span>
      <button type="button" class="crumb-btn" onclick={() => onSelectPage(crumb.id)}>
        {crumb.title}
      </button>
    {/each}
  </nav>

  <div class="editor-actions">
    <Badge tone={saving || isDirty ? "warn" : "neutral"} size="sm">
      {saving ? "Enregistrement…" : isDirty ? "Modifié" : "Enregistré"}
    </Badge>

    <select
      class="ds-select compact-sel"
      value={page.projectKey}
      aria-label="Projet associé"
      onchange={(e) =>
        void onUpdatePage({
          id: page.id,
          title: null,
          projectKey: (e.currentTarget as HTMLSelectElement).value,
          icon: null,
          isPinned: null,
        })}
    >
      {#each projectOptions as opt (opt)}
        <option value={opt}>{opt}</option>
      {/each}
    </select>

    <button
      type="button"
      class="ds-btn ds-btn-ghost ds-btn-sm"
      class:is-pinned={page.isPinned}
      title={page.isPinned ? "Désépingler" : "Épingler"}
      onclick={() =>
        void onUpdatePage({
          id: page.id,
          title: null,
          projectKey: null,
          icon: null,
          isPinned: !page.isPinned,
        })}
    >
      <AppIcon name="pin" size={13} />
      <span>{page.isPinned ? "Épinglée" : "Épingler"}</span>
    </button>

    <button type="button" class="ds-btn ds-btn-subtle ds-btn-sm" onclick={() => void onCopyMarkdown()}>
      <AppIcon name="copy" size={13} />
      <span>Copier MD</span>
    </button>

    {#if confirmDelete}
      <button type="button" class="ds-btn ds-btn-danger ds-btn-sm" onclick={() => void onDeletePage(page.id)}>
        Confirmer
      </button>
      <button type="button" class="ds-btn ds-btn-ghost ds-btn-sm" onclick={() => (confirmDelete = false)}>
        Annuler
      </button>
    {:else}
      <button type="button" class="ds-btn ds-btn-ghost ds-btn-sm" onclick={() => (confirmDelete = true)}>
        <AppIcon name="trash" size={13} />
      </button>
    {/if}
  </div>
</header>

<style>
  .editor-bar { display: flex; align-items: center; justify-content: space-between; gap: 12px; flex-wrap: wrap; padding-bottom: 12px; border-bottom: 1px solid var(--border); }
  .crumbs { display: flex; align-items: center; gap: 6px; font-size: 12px; color: var(--muted); min-width: 0; overflow: hidden; }
  .crumb-root { font-weight: 600; color: var(--text-secondary); }
  .crumb-btn { border: none; background: transparent; color: inherit; font: inherit; cursor: pointer; padding: 2px 5px; border-radius: 5px; white-space: nowrap; overflow: hidden; text-overflow: ellipsis; max-width: 180px; }
  .crumb-btn:hover { background: var(--bg-hover); color: var(--text); }
  .editor-actions { display: flex; align-items: center; gap: 6px; flex-wrap: wrap; }
  .compact-sel { height: 28px; font-size: 12px; }
  .is-pinned { background: var(--surface-2); color: var(--text); }
</style>
