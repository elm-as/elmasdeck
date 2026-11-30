<script lang="ts">
  import type { AudioLevels } from "./audio-levels-session.svelte";

  interface Props {
    levels: AudioLevels;
    hasSignal: boolean;
    size?: "sm" | "md" | "lg";
    overlay?: boolean;
  }

  let { levels, hasSignal, size = "md", overlay = false }: Props = $props();

  // Keep a small visible floor so bars stay legible between beats.
  function barScale(level: number): number {
    return 0.18 + Math.max(0, Math.min(1, level)) * 0.82;
  }
</script>

<span
  class="eq"
  class:overlay
  class:live={hasSignal}
  class:sm={size === "sm"}
  class:lg={size === "lg"}
  aria-hidden="true"
>
  <span style={hasSignal ? `transform: scaleY(${barScale(levels[0])})` : undefined}></span>
  <span style={hasSignal ? `transform: scaleY(${barScale(levels[1])})` : undefined}></span>
  <span style={hasSignal ? `transform: scaleY(${barScale(levels[2])})` : undefined}></span>
</span>

<style>
  .eq {
    display: inline-flex;
    align-items: flex-end;
    justify-content: center;
    gap: 2.5px;
    height: 16px;
    flex-shrink: 0;
  }

  .eq.overlay {
    position: absolute;
    inset: 0;
    height: auto;
    padding-bottom: 7px;
    background: rgba(0, 0, 0, 0.42);
  }

  .eq.sm {
    gap: 2px;
    height: 13px;
  }

  .eq.lg {
    gap: 3.5px;
    padding-bottom: 12px;
  }

  .eq span {
    width: 3px;
    height: 16px;
    border-radius: 2px;
    background: #1db954;
    transform-origin: bottom;
    transform: scaleY(0.35);
    will-change: transform;
    animation: eq-bar-1 0.82s ease-in-out -0.2s infinite;

    @media (prefers-reduced-motion: reduce) {
      animation-duration: 2.2s;
    }
  }

  .eq.sm span {
    width: 2.5px;
    height: 13px;
  }

  .eq.lg span {
    width: 4px;
    height: 24px;
    border-radius: 2.5px;
  }

  .eq.live span {
    animation: none;
    transition: transform 55ms linear;
  }

  .eq span:nth-child(2) {
    animation-name: eq-bar-2;
    animation-duration: 0.68s;
    animation-delay: -0.45s;

    @media (prefers-reduced-motion: reduce) {
      animation-duration: 1.9s;
    }
  }

  .eq span:nth-child(3) {
    animation-name: eq-bar-3;
    animation-duration: 0.76s;
    animation-delay: -0.1s;

    @media (prefers-reduced-motion: reduce) {
      animation-duration: 2.1s;
    }
  }

  @keyframes eq-bar-1 {
    0%, 100% { transform: scaleY(0.25); }
    35% { transform: scaleY(0.95); }
    65% { transform: scaleY(0.45); }
  }

  @keyframes eq-bar-2 {
    0%, 100% { transform: scaleY(0.9); }
    40% { transform: scaleY(0.28); }
    75% { transform: scaleY(0.75); }
  }

  @keyframes eq-bar-3 {
    0%, 100% { transform: scaleY(0.4); }
    30% { transform: scaleY(0.22); }
    60% { transform: scaleY(1); }
  }
</style>
