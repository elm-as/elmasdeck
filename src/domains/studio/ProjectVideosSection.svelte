<script lang="ts">
  import AppIcon from "../shell/AppIcon.svelte";
  import { extractYoutubeId, youtubeEmbedUrl, youtubeThumbnailUrl } from "./studio-service";
  import type { ProjectVideo } from "./studio-types";

  interface Props {
    videos: readonly ProjectVideo[];
    onChange: (next: ProjectVideo[]) => void;
    onOpenExternal: (url: string) => void;
  }

  let { videos, onChange, onOpenExternal }: Props = $props();

  let videoUrl = $state("");
  let videoTitle = $state("");
  let videoError = $state<string | null>(null);
  let playingYoutubeId = $state<string | null>(null);

  function handleAddVideo(event: Event) {
    event.preventDefault();
    const id = extractYoutubeId(videoUrl);
    if (!id) {
      videoError = "Lien YouTube non reconnu.";
      return;
    }
    videoError = null;
    const entry: ProjectVideo = {
      id: crypto.randomUUID(),
      youtubeId: id,
      url: `https://www.youtube.com/watch?v=${id}`,
      title: videoTitle.trim() || `Vidéo ${id}`,
    };
    onChange([entry, ...videos]);
    videoUrl = "";
    videoTitle = "";
  }
</script>

<section class="studio-card">
  <header class="studio-card-head">
    <div class="studio-card-title">
      <svg width="14" height="14" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.9" aria-hidden="true">
        <rect x="2.5" y="5" width="19" height="14" rx="3" />
        <path d="M10 9.5l5 2.5-5 2.5v-5z" fill="currentColor" stroke="none" />
      </svg>
      <h3>Vidéos YouTube</h3>
    </div>
    <span class="studio-counter tabular">{videos.length}</span>
  </header>

  <form class="video-form" onsubmit={handleAddVideo}>
    <div class="video-inputs">
      <input class="studio-field" bind:value={videoUrl} placeholder="Lien YouTube…" />
      <input class="studio-field" bind:value={videoTitle} placeholder="Titre (optionnel)" />
    </div>
    <button type="submit" class="btn btn-soft" disabled={!videoUrl.trim()}>Ajouter</button>
  </form>
  {#if videoError}<p class="err">{videoError}</p>{/if}

  {#if playingYoutubeId}
    <div class="player-box">
      <iframe
        src={youtubeEmbedUrl(playingYoutubeId)}
        title="Lecteur YouTube"
        allow="autoplay; encrypted-media; picture-in-picture"
        allowfullscreen
      ></iframe>
      <button type="button" class="btn btn-ghost close-player" onclick={() => (playingYoutubeId = null)}>
        Fermer la vidéo
      </button>
    </div>
  {/if}

  {#if videos.length === 0}
    <p class="empty-hint">Colle un lien YouTube pour garder tes démos ou références sous la main.</p>
  {:else}
    <div class="thumb-grid">
      {#each videos as video (video.id)}
        <article class="media-card">
          <button type="button" class="thumb-btn" onclick={() => (playingYoutubeId = video.youtubeId)}>
            <img src={youtubeThumbnailUrl(video.youtubeId)} alt={video.title} />
            <span class="play-pill"><AppIcon name="play" size={13} /></span>
          </button>
          <div class="card-foot">
            <span class="caption" title={video.title}>{video.title}</span>
            <div class="card-actions">
              <button type="button" class="icon-btn" title="Ouvrir sur YouTube" aria-label="Ouvrir sur YouTube" onclick={() => onOpenExternal(video.url)}>
                <AppIcon name="external-link" size={13} />
              </button>
              <button
                type="button"
                class="icon-btn"
                title="Supprimer"
                aria-label="Supprimer"
                onclick={() => onChange(videos.filter((v) => v.id !== video.id))}
              >
                <AppIcon name="close" size={13} />
              </button>
            </div>
          </div>
        </article>
      {/each}
    </div>
  {/if}
</section>

<style>
  .video-form { display: flex; gap: 8px; align-items: stretch; }
  .video-inputs { flex: 1; min-width: 0; display: grid; grid-template-columns: minmax(0, 1.35fr) minmax(0, 1fr); gap: 6px; }
  .err { margin: 0; font-size: 12px; color: var(--status-err-text); }
  .empty-hint { margin: 0; font-size: 12px; color: var(--text-muted); }

  .player-box { display: flex; flex-direction: column; gap: 6px; }
  .player-box iframe { width: 100%; aspect-ratio: 16 / 9; border: none; border-radius: 10px; background: #000; }
  .close-player { align-self: flex-end; }

  .thumb-grid { display: grid; grid-template-columns: repeat(auto-fill, minmax(165px, 1fr)); gap: 10px; }

  .media-card {
    border-radius: 9px;
    overflow: hidden;
    background: var(--bg-input);
    border: 1px solid var(--border-hairline);
    transition: border-color 0.14s ease;
  }

  .media-card:hover { border-color: var(--border-strong); }

  .thumb-btn {
    position: relative;
    display: block;
    width: 100%;
    aspect-ratio: 16 / 10;
    padding: 0;
    border: none;
    background: var(--bg-stage);
    cursor: pointer;
    overflow: hidden;
  }

  .thumb-btn img { width: 100%; height: 100%; object-fit: cover; display: block; }

  .play-pill {
    position: absolute;
    left: 50%;
    top: 50%;
    transform: translate(-50%, -50%);
    width: 34px;
    height: 34px;
    border-radius: 50%;
    background: rgba(0, 0, 0, 0.72);
    color: #fff;
    display: inline-flex;
    align-items: center;
    justify-content: center;
    font-size: 13px;
    transition: transform 0.14s ease, background-color 0.14s ease, color 0.14s ease;
  }

  .thumb-btn:hover .play-pill {
    transform: translate(-50%, -50%) scale(1.08);
    background: var(--accent);
    color: var(--text-on-accent);
  }

  .card-foot { padding: 6px 8px; display: flex; align-items: center; justify-content: space-between; gap: 4px; }
  .caption { font-size: 11.5px; color: var(--text-secondary); overflow: hidden; text-overflow: ellipsis; white-space: nowrap; }
  .card-actions { display: flex; flex-shrink: 0; }
</style>
