<script lang="ts">
  import AppIcon from "../shell/AppIcon.svelte";
  import { compressImageFile } from "./studio-service";
  import type { ProjectPhoto } from "./studio-types";

  interface Props {
    photos: readonly ProjectPhoto[];
    onChange: (next: ProjectPhoto[]) => void;
  }

  let { photos, onChange }: Props = $props();

  let lightboxPhoto = $state<ProjectPhoto | null>(null);
  let isDraggingFiles = $state(false);

  async function importImageFiles(files: File[]) {
    const images = files.filter((f) => f.type.startsWith("image/"));
    if (images.length === 0) return;
    const added: ProjectPhoto[] = [];
    for (const file of images) {
      const src = await compressImageFile(file);
      added.push({
        id: crypto.randomUUID(),
        src,
        caption: file.name.replace(/\.[^.]+$/, ""),
      });
    }
    onChange([...added, ...photos]);
  }

  async function handlePhotoFiles(event: Event) {
    const input = event.currentTarget as HTMLInputElement;
    await importImageFiles(Array.from(input.files ?? []));
    input.value = "";
  }

  async function handlePhotoDrop(event: DragEvent) {
    event.preventDefault();
    isDraggingFiles = false;
    await importImageFiles(Array.from(event.dataTransfer?.files ?? []));
  }
</script>

<section class="studio-card" class:drag-over={isDraggingFiles} aria-label="Photos et captures">
  <div
    class="drop-surface"
    role="group"
    ondragover={(e) => {
      e.preventDefault();
      isDraggingFiles = true;
    }}
    ondragleave={() => (isDraggingFiles = false)}
    ondrop={(e) => void handlePhotoDrop(e)}
  >
  <header class="studio-card-head">
    <div class="studio-card-title">
      <svg width="14" height="14" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.9" aria-hidden="true">
        <rect x="3" y="5" width="18" height="14" rx="2" />
        <circle cx="8.5" cy="10" r="1.5" />
        <path d="M21 15l-5-5L5 19" />
      </svg>
      <h3>Photos & Captures</h3>
      {#if photos.length > 0}
        <span class="studio-counter tabular">{photos.length}</span>
      {/if}
    </div>
    <label class="btn btn-soft upload-btn">
      Importer
      <input type="file" accept="image/*" multiple hidden onchange={(e) => void handlePhotoFiles(e)} />
    </label>
  </header>

  {#if photos.length === 0}
    <label class="dropzone">
      <svg width="20" height="20" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.6" aria-hidden="true">
        <path d="M12 16V4m0 0l-4 4m4-4l4 4" />
        <path d="M4 17v1a2 2 0 0 0 2 2h12a2 2 0 0 0 2-2v-1" />
      </svg>
      <span class="drop-title">Glisse des captures ici ou clique pour importer</span>
      <span class="drop-sub">Maquettes, screenshots ou références visuelles</span>
      <input type="file" accept="image/*" multiple hidden onchange={(e) => void handlePhotoFiles(e)} />
    </label>
  {:else}
    <div class="thumb-grid">
      {#each photos as photo (photo.id)}
        <article class="media-card">
          <button type="button" class="thumb-btn" onclick={() => (lightboxPhoto = photo)}>
            <img src={photo.src} alt={photo.caption} />
          </button>
          <div class="card-foot">
            <span class="caption" title={photo.caption}>{photo.caption}</span>
            <button
              type="button"
              class="icon-btn"
              title="Supprimer"
              aria-label="Supprimer"
              onclick={() => onChange(photos.filter((p) => p.id !== photo.id))}
            >
              <AppIcon name="close" size={13} />
            </button>
          </div>
        </article>
      {/each}
    </div>
  {/if}
  </div>
</section>

{#if lightboxPhoto}
  <div class="lightbox" role="dialog" aria-label={lightboxPhoto.caption}>
    <button type="button" class="lightbox-bg" aria-label="Fermer" onclick={() => (lightboxPhoto = null)}></button>
    <figure class="lightbox-body">
      <img src={lightboxPhoto.src} alt={lightboxPhoto.caption} />
      <figcaption>{lightboxPhoto.caption}</figcaption>
    </figure>
  </div>
{/if}

<style>
  .drop-surface { display: flex; flex-direction: column; gap: 12px; }
  .drag-over { border-color: var(--accent); }
  .upload-btn { cursor: pointer; }

  .dropzone {
    display: flex;
    flex-direction: column;
    align-items: center;
    justify-content: center;
    gap: 5px;
    padding: 24px 16px;
    border-radius: var(--radius-md);
    border: 1px dashed var(--border-strong);
    background: var(--bg-subtle);
    color: var(--text-muted);
    text-align: center;
    cursor: pointer;
    transition: background-color 0.14s ease, border-color 0.14s ease, color 0.14s ease;
  }

  .dropzone:hover {
    background: var(--accent-dim);
    border-color: var(--accent-border);
    color: var(--text-secondary);
  }

  .drop-title { font-size: 12.5px; font-weight: 500; color: var(--text-secondary); }
  .drop-sub { font-size: 11.5px; color: var(--text-muted); }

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
  .card-foot { padding: 6px 8px; display: flex; align-items: center; justify-content: space-between; gap: 4px; }
  .caption { font-size: 11.5px; color: var(--text-secondary); overflow: hidden; text-overflow: ellipsis; white-space: nowrap; }

  .lightbox { position: fixed; inset: 0; z-index: 60; display: flex; align-items: center; justify-content: center; }

  .lightbox-bg {
    position: absolute;
    inset: 0;
    border: none;
    background: rgba(0, 0, 0, 0.78);
    backdrop-filter: blur(8px);
    cursor: zoom-out;
  }

  .lightbox-body { position: relative; z-index: 1; margin: 0; max-width: 86vw; max-height: 86vh; display: flex; flex-direction: column; gap: 8px; }
  .lightbox-body img { max-width: 86vw; max-height: 78vh; border-radius: 10px; object-fit: contain; }
  .lightbox-body figcaption { text-align: center; color: #e5e7eb; font-size: 12.5px; }
</style>
