<script lang="ts">
  import AppIcon from "../shell/AppIcon.svelte";
  import {
    fetchSpotifyDevices,
    fetchSpotifyPlaylists,
    fetchSpotifyQueue,
    fetchSpotifySavedTracks,
    formatTrackTime,
    searchSpotifyTracks,
  } from "./spotify-service";
  import type { SpotifySession } from "./spotify-session.svelte";
  import type { SpotifyCollection, SpotifyDevice, SpotifyLibraryTab, SpotifyTrack } from "./spotify-types";

  interface Props {
    session: SpotifySession;
    tab: SpotifyLibraryTab;
    onTabChange: (tab: SpotifyLibraryTab) => void;
  }

  let { session, tab, onTabChange }: Props = $props();

  const TABS: { id: SpotifyLibraryTab; label: string }[] = [
    { id: "liked", label: "Likés" },
    { id: "playlists", label: "Playlists" },
    { id: "search", label: "Recherche" },
    { id: "queue", label: "File" },
    { id: "devices", label: "Appareils" },
  ];

  let query = $state("");
  let liked = $state<SpotifyTrack[]>([]);
  let results = $state<SpotifyTrack[]>([]);
  let playlists = $state<SpotifyCollection[]>([]);
  let queue = $state<SpotifyTrack[]>([]);
  let devices = $state<SpotifyDevice[]>([]);
  let isLoading = $state(false);
  let loadError = $state<string | null>(null);

  async function load(task: () => Promise<void>) {
    isLoading = true;
    loadError = null;
    try {
      await task();
    } catch (err) {
      loadError = err instanceof Error ? err.message : String(err);
    } finally {
      isLoading = false;
    }
  }

  $effect(() => {
    const current = tab;
    if (current === "liked") void load(async () => void (liked = await fetchSpotifySavedTracks()));
    if (current === "playlists") void load(async () => void (playlists = await fetchSpotifyPlaylists()));
    if (current === "queue") void load(async () => void (queue = await fetchSpotifyQueue()));
    if (current === "devices") void load(async () => void (devices = await fetchSpotifyDevices()));
  });

  function handleSearch(event: Event) {
    event.preventDefault();
    void load(async () => void (results = await searchSpotifyTracks(query)));
  }

  async function handleTransfer(deviceId: string) {
    await session.run({ type: "transfer", deviceId });
    devices = await fetchSpotifyDevices();
  }
</script>

<div class="library">
  <div class="segmented tabs">
    {#each TABS as item (item.id)}
      <button type="button" class:active={tab === item.id} onclick={() => onTabChange(item.id)}>{item.label}</button>
    {/each}
  </div>

  {#if tab === "search"}
    <form class="search-row" onsubmit={handleSearch}>
      <input class="search-field" type="search" bind:value={query} placeholder="Titre, artiste…" />
    </form>
  {/if}

  <div class="list">
    {#if loadError}
      <p class="note error">{loadError}</p>
    {:else if isLoading}
      <p class="note">Chargement…</p>
    {:else if tab === "liked" || tab === "search" || tab === "queue"}
      {#each tab === "liked" ? liked : tab === "search" ? results : queue as item (item.uri)}
        <div class="row">
          <button type="button" class="row-main" onclick={() => void session.run({ type: "playTrack", uri: item.uri })}>
            {#if item.coverUrl}<img src={item.coverUrl} alt="" />{:else}<span class="thumb"></span>{/if}
            <span class="text">
              <span class="name">{item.title}</span>
              <span class="sub">{item.artists}</span>
            </span>
          </button>
          <span class="sub tabular">{formatTrackTime(item.durationMs)}</span>
          {#if tab === "search"}
            <button type="button" class="icon-btn" title="Ajouter à la file" aria-label="Ajouter à la file" onclick={() => void session.run({ type: "queue", uri: item.uri })}>
              <AppIcon name="plus" size={14} />
            </button>
          {/if}
        </div>
      {:else}
        <p class="note">{tab === "search" ? "Lance une recherche." : "File d'attente vide."}</p>
      {/each}
    {:else if tab === "playlists"}
      {#each playlists as playlist (playlist.id)}
        <button type="button" class="row row-main" onclick={() => void session.run({ type: "playContext", uri: playlist.uri })}>
          {#if playlist.imageUrl}<img src={playlist.imageUrl} alt="" />{:else}<span class="thumb"></span>{/if}
          <span class="text">
            <span class="name">{playlist.name}</span>
            <span class="sub tabular">{playlist.subtitle}</span>
          </span>
        </button>
      {:else}
        <p class="note">Aucune playlist.</p>
      {/each}
    {:else}
      {#each devices as device (device.id)}
        <button type="button" class="row row-main" onclick={() => void handleTransfer(device.id)}>
          <span class="status-dot {device.isActive ? 'dot-ok' : 'dot-idle'}"></span>
          <span class="text">
            <span class="name">{device.name}</span>
            <span class="sub">{device.kind}</span>
          </span>
        </button>
      {:else}
        <p class="note">Aucun appareil. Ouvre Spotify sur ce PC ou ton téléphone.</p>
      {/each}
    {/if}
  </div>

  <footer class="foot">
    <button type="button" class="btn btn-ghost" onclick={() => void session.disconnect()}>Déconnecter Spotify</button>
  </footer>
</div>

<style>
  .library {
    flex: 1;
    min-height: 0;
    display: flex;
    flex-direction: column;
  }

  .tabs {
    margin: 10px 12px 6px;
    align-self: flex-start;
  }

  .search-row {
    padding: 4px 12px 6px;
  }

  .search-row input {
    width: 100%;
  }

  .list {
    flex: 1;
    min-height: 0;
    overflow-y: auto;
    padding: 4px 6px;
  }

  .row {
    display: flex;
    align-items: center;
    gap: 6px;
    width: 100%;
    padding: 5px 6px;
    border-radius: 6px;
  }

  .row:hover {
    background: var(--bg-hover);
  }

  .row-main {
    flex: 1;
    min-width: 0;
    display: flex;
    align-items: center;
    gap: 10px;
    border: none;
    background: none;
    text-align: left;
    cursor: pointer;
    color: inherit;
    padding: 0;
  }

  button.row {
    padding: 5px 6px;
  }

  img,
  .thumb {
    width: 36px;
    height: 36px;
    border-radius: 4px;
    object-fit: cover;
    flex-shrink: 0;
    background: var(--bg-track);
  }

  .text {
    min-width: 0;
    display: flex;
    flex-direction: column;
  }

  .name {
    font-size: 12.5px;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }

  .sub {
    font-size: 11px;
    color: var(--text-muted);
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }

  .note {
    padding: 16px 8px;
    margin: 0;
    color: var(--text-muted);
    font-size: 12px;
  }

  .error {
    color: var(--status-warn);
  }

  .foot {
    padding: 6px 8px;
    border-top: 1px solid var(--border-hairline);
    display: flex;
    justify-content: flex-end;
  }
</style>
