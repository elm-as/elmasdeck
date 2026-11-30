<script lang="ts">
  import { APP_ICONS, type AppIconName } from "./app-icons";

  interface Props {
    name: AppIconName;
    size?: number;
    strokeWidth?: number;
    class?: string;
  }

  let {
    name,
    size = 15,
    strokeWidth = 1.8,
    class: className = "",
  }: Props = $props();

  let spec = $derived(APP_ICONS[name]);
</script>

<svg
  class="app-icon {className}"
  width={size}
  height={size}
  viewBox={spec.viewBox ?? "0 0 24 24"}
  fill={spec.filled ? "currentColor" : "none"}
  stroke={spec.filled ? "none" : "currentColor"}
  stroke-width={spec.filled ? undefined : strokeWidth}
  stroke-linecap="round"
  stroke-linejoin="round"
  aria-hidden="true"
>
  {#each spec.paths as pathD}
    <path d={pathD} />
  {/each}
</svg>

<style>
  .app-icon {
    display: inline-block;
    flex-shrink: 0;
    vertical-align: middle;
  }
</style>
