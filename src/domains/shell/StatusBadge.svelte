<script lang="ts">
  import type { Snippet } from "svelte";

  export type BadgeTone = "neutral" | "ok" | "warn" | "err" | "info" | "idle" | "accent";

  interface Props {
    tone?: BadgeTone;
    dot?: boolean;
    mono?: boolean;
    title?: string;
    children: Snippet;
  }

  let {
    tone = "neutral",
    dot = false,
    mono = false,
    title,
    children,
  }: Props = $props();

  const TONE_CLASS: Record<BadgeTone, string> = {
    neutral: "",
    ok: "badge-ok",
    warn: "badge-warn",
    err: "badge-err",
    info: "badge-info",
    idle: "badge-idle",
    accent: "badge-accent",
  };

  const DOT_CLASS: Record<BadgeTone, string> = {
    neutral: "dot-idle",
    ok: "dot-ok",
    warn: "dot-warn",
    err: "dot-err",
    info: "dot-info",
    idle: "dot-idle",
    accent: "dot-accent",
  };
</script>

<span class="badge {TONE_CLASS[tone]} {mono ? 'tabular' : ''}" {title}>
  {#if dot}
    <span class="status-dot {DOT_CLASS[tone]}" aria-hidden="true"></span>
  {/if}
  {@render children()}
</span>
