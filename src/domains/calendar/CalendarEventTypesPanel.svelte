<script lang="ts">
  import Badge from "../design-system/Badge.svelte";
  import EmptyState from "../design-system/EmptyState.svelte";
  import AppIcon from "../shell/AppIcon.svelte";
  import { DURATION_OPTIONS } from "./calendar-meta";
  import type { CreateEventTypeInput, EventTypeRecord } from "./generated-types";

  interface Props {
    eventTypes: readonly EventTypeRecord[];
    projectOptions: readonly string[];
    mutating?: boolean;
    onCreate: (input: CreateEventTypeInput) => Promise<void>;
    onToggleActive: (id: string, isActive: boolean) => Promise<void>;
    onDelete: (id: string) => Promise<void>;
    onBookWithType: (eventType: EventTypeRecord) => void;
  }

  let {
    eventTypes,
    projectOptions,
    mutating = false,
    onCreate,
    onToggleActive,
    onDelete,
    onBookWithType,
  }: Props = $props();

  let title = $state("");
  let description = $state("");
  let durationMinutes = $state(30);
  let location = $state("Google Meet");
  let projectKey = $state("Personnel");

  async function handleCreate(event: Event): Promise<void> {
    event.preventDefault();
    if (!title.trim()) return;
    await onCreate({
      title: title.trim(),
      description: description.trim() || null,
      durationMinutes,
      location: location.trim() || null,
      projectKey,
    });
    title = "";
    description = "";
  }
</script>

<div class="types-wrap">
  <form class="ds-card-nested type-form" onsubmit={(e) => void handleCreate(e)}>
    <div class="form-heading">Nouveau type de créneau (Cal.diy)</div>
    <div class="form-row">
      <input
        type="text"
        class="ds-input flex-grow"
        placeholder="Ex. Point partenariat DaloaMarket, Revue sprint…"
        bind:value={title}
      />
      <select class="ds-select" bind:value={durationMinutes} aria-label="Durée en minutes">
        {#each DURATION_OPTIONS as dur (dur)}
          <option value={dur}>{dur} min</option>
        {/each}
      </select>
      <input type="text" class="ds-input loc-input" placeholder="Lieu / lien" bind:value={location} />
      <select class="ds-select" bind:value={projectKey} aria-label="Projet associé">
        {#each projectOptions as opt (opt)}
          <option value={opt}>{opt}</option>
        {/each}
      </select>
      <button type="submit" class="ds-btn ds-btn-primary ds-btn-sm" disabled={mutating || !title.trim()}>
        <AppIcon name="plus" size={13} />
        <span>Créer</span>
      </button>
    </div>
    <input
      type="text"
      class="ds-input"
      placeholder="Description courte optionnelle…"
      bind:value={description}
    />
  </form>

  {#if eventTypes.length === 0}
    <EmptyState
      icon="clock"
      title="Aucun type de créneau"
      description="Créez des modèles de rendez-vous réutilisables (15, 30, 60 min) liés à vos projets."
    />
  {:else}
    <div class="ds-list-group">
      {#each eventTypes as evt (evt.id)}
        <div class="ds-list-row type-row" class:is-off={!evt.isActive}>
          <div class="type-main">
            <div class="type-title-line">
              <span class="type-title">{evt.title}</span>
              <span class="slug-mono">/{evt.slug}</span>
              <Badge tone={evt.isActive ? "ok" : "neutral"} size="sm">
                {evt.isActive ? "Actif" : "En pause"}
              </Badge>
            </div>
            <div class="type-meta">
              <span class="tabular-nums">{evt.durationMinutes} min</span>
              <span>·</span>
              <span>{evt.location}</span>
              <span>·</span>
              <span>{evt.projectKey}</span>
              {#if evt.description}
                <span>·</span>
                <span>{evt.description}</span>
              {/if}
            </div>
          </div>

          <div class="type-actions">
            <button
              type="button"
              class="ds-btn ds-btn-subtle ds-btn-sm"
              onclick={() => onBookWithType(evt)}
            >
              <AppIcon name="calendar" size={13} />
              <span>Planifier</span>
            </button>
            <button
              type="button"
              class="ds-btn ds-btn-ghost ds-btn-sm"
              onclick={() => void onToggleActive(evt.id, !evt.isActive)}
            >
              {evt.isActive ? "Désactiver" : "Activer"}
            </button>
            <button
              type="button"
              class="ds-btn ds-btn-ghost ds-btn-sm"
              aria-label={`Supprimer ${evt.title}`}
              onclick={() => void onDelete(evt.id)}
            >
              <AppIcon name="trash" size={13} />
            </button>
          </div>
        </div>
      {/each}
    </div>
  {/if}
</div>

<style>
  .types-wrap { display: flex; flex-direction: column; gap: 14px; }
  .type-form { padding: 14px 16px; display: flex; flex-direction: column; gap: 10px; }
  .form-heading { font-size: 12.5px; font-weight: 600; color: var(--text); }
  .form-row { display: flex; align-items: center; gap: 8px; flex-wrap: wrap; }
  .flex-grow { flex: 1; min-width: 210px; }
  .loc-input { width: 145px; }

  .type-row { display: flex; align-items: center; justify-content: space-between; gap: 12px; flex-wrap: wrap; }
  .type-row.is-off { opacity: 0.65; }
  .type-main { display: flex; flex-direction: column; gap: 4px; min-width: 0; flex: 1; }
  .type-title-line { display: flex; align-items: center; gap: 8px; flex-wrap: wrap; }
  .type-title { font-size: 13.5px; font-weight: 600; color: var(--text); }
  .slug-mono { font-family: var(--font-mono, monospace); font-size: 11.5px; color: var(--muted); }
  .type-meta { display: flex; align-items: center; gap: 6px; flex-wrap: wrap; font-size: 12px; color: var(--muted); }
  .type-actions { display: flex; align-items: center; gap: 6px; }
</style>
