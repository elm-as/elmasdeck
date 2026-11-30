<script lang="ts">
  import ProjectPhotosSection from "./ProjectPhotosSection.svelte";
  import ProjectVideosSection from "./ProjectVideosSection.svelte";
  import type { ProjectPhoto, ProjectVideo } from "./studio-types";

  interface Props {
    videos: readonly ProjectVideo[];
    photos: readonly ProjectPhoto[];
    onVideosChange: (next: ProjectVideo[]) => void;
    onPhotosChange: (next: ProjectPhoto[]) => void;
    onOpenExternal: (url: string) => void;
  }

  let { videos, photos, onVideosChange, onPhotosChange, onOpenExternal }: Props = $props();
</script>

<div class="media-stack">
  <ProjectVideosSection {videos} onChange={onVideosChange} {onOpenExternal} />
  <ProjectPhotosSection {photos} onChange={onPhotosChange} />
</div>

<style>
  .media-stack {
    display: grid;
    grid-template-columns: repeat(auto-fit, minmax(340px, 1fr));
    gap: 16px;
    align-items: start;
  }
</style>
