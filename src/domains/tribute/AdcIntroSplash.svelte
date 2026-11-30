<script lang="ts">
  import AppIcon from "../shell/AppIcon.svelte";
  import AdcBrandMark from "./AdcBrandMark.svelte";
  import SignatureWallViewer from "./SignatureWallViewer.svelte";
  import { ADC_TRIBUTE_META } from "./tribute-assets";

  interface Props {
    open: boolean;
    onComplete: () => void;
  }

  let { open, onComplete }: Props = $props();

  let phase = $state<"brand" | "signatures" | "exiting">("brand");
  let isInspecting = $state(false);
  let isPaused = $state(false);
  let hasCompletedOnce = false;

  const prefersReducedMotion = (): boolean =>
    typeof window !== "undefined" &&
    window.matchMedia?.("(prefers-reduced-motion: reduce)").matches === true;

  function startExit(): void {
    if (phase === "exiting" || hasCompletedOnce) return;
    hasCompletedOnce = true;
    phase = "exiting";
    const delay = prefersReducedMotion() ? 0 : 420;
    window.setTimeout(() => onComplete(), delay);
  }

  $effect(() => {
    if (!open) return;
    hasCompletedOnce = false;
    phase = "brand";
    isInspecting = false;
    isPaused = false;
    const brandDelay = prefersReducedMotion() ? 350 : 1650;
    const brandTimer = window.setTimeout(() => {
      if (phase === "brand") phase = "signatures";
    }, brandDelay);
    return () => window.clearTimeout(brandTimer);
  });

  $effect(() => {
    if (!open || phase !== "signatures" || isPaused || isInspecting) return;
    const exitTimer = window.setTimeout(() => startExit(), 5200);
    return () => window.clearTimeout(exitTimer);
  });

  function handleWindowKeydown(event: KeyboardEvent): void {
    if (!open) return;
    if (event.key === "Escape" || (event.key === "Enter" && !isInspecting)) {
      event.preventDefault();
      startExit();
    }
  }
</script>

<svelte:window onkeydown={handleWindowKeydown} />

{#if open}
  <div
    class="adc-splash"
    class:is-exiting={phase === "exiting"}
    role="dialog"
    aria-modal="true"
    aria-label="Ouverture Édition Anniversaire Elmas par ADC"
    tabindex="-1"
  >
    {#if phase === "brand"}
      <div class="brand-stage">
        <div class="orbital-halo" aria-hidden="true"></div>
        <div class="brand-emblem">
          <AdcBrandMark variant="mark" height={74} forceLightInk />
        </div>
        <span class="brand-eyebrow">{ADC_TRIBUTE_META.eyebrow}</span>
        <div class="brand-wordmark">
          <AdcBrandMark variant="wordmark" height={26} forceLightInk />
        </div>
        <div class="brand-hairline" aria-hidden="true"></div>
        <span class="brand-edition">{ADC_TRIBUTE_META.dedication}</span>
      </div>
    {:else}
      <div class="sig-stage" class:is-inspecting={isInspecting}>
        <header class="sig-top">
          <div class="sig-brand-lockup">
            <AdcBrandMark variant="horizontal" height={22} forceLightInk />
            <span class="edition-pill">{ADC_TRIBUTE_META.editionBadge}</span>
          </div>

          <button type="button" class="splash-skip" onclick={startExit}>
            <span>Passer</span>
            <AppIcon name="arrow-right" size={13} />
          </button>
        </header>

        <div class="sig-hero">
          <h1>{ADC_TRIBUTE_META.headline}</h1>
          <p>{ADC_TRIBUTE_META.subheadline}</p>
        </div>

        {#if isInspecting}
          <div class="viewer-wrap">
            <SignatureWallViewer />
          </div>
        {:else}
          <button
            type="button"
            class="wall-card"
            title="Cliquer pour inspecter et zoomer sur les signatures"
            onmouseenter={() => (isPaused = true)}
            onmouseleave={() => (isPaused = false)}
            onclick={() => (isInspecting = true)}
          >
            <img
              src={ADC_TRIBUTE_META.signaturesWallPath}
              alt="Joyeux Anniversaire Elmas ! Mur de signatures Avalonia Dev Community"
              draggable="false"
            />
            <span class="sheen" aria-hidden="true"></span>
          </button>
        {/if}

        <footer class="sig-foot">
          {#if !isInspecting}
            <div class="progress-track" aria-hidden="true">
              <div class="progress-fill" class:is-paused={isPaused}></div>
            </div>
          {/if}

          <div class="foot-actions">
            <button
              type="button"
              class="splash-btn splash-btn-ghost"
              onclick={() => (isInspecting = !isInspecting)}
            >
              <AppIcon name={isInspecting ? "minimize" : "zoom-in"} size={14} />
              <span>{isInspecting ? "Vue rapide" : "Inspecter les signatures"}</span>
            </button>

            <button type="button" class="splash-btn splash-btn-primary" onclick={startExit}>
              <AppIcon name="sparkles" size={14} />
              <span>Entrer dans ElmasDeck</span>
            </button>
          </div>
        </footer>
      </div>
    {/if}
  </div>
{/if}

<style>
  .adc-splash {
    position: fixed;
    inset: 0;
    z-index: 950;
    background: #070709;
    color: #fafafa;
    display: flex;
    align-items: center;
    justify-content: center;
    padding: 28px;
    overflow: hidden;
    transition: opacity 420ms var(--ease-out), transform 420ms var(--ease-out);
  }
  .adc-splash.is-exiting { opacity: 0; transform: scale(1.025); pointer-events: none; }

  .brand-stage {
    position: relative;
    display: flex;
    flex-direction: column;
    align-items: center;
    text-align: center;
    gap: 14px;
  }
  .orbital-halo {
    position: absolute;
    width: 340px;
    height: 340px;
    top: -96px;
    border-radius: 50%;
    background: radial-gradient(circle, rgba(255, 255, 255, 0.1) 0%, transparent 68%);
    pointer-events: none;
    animation: adc-halo-pulse 1.8s var(--ease-out) both;
  }
  .brand-emblem { animation: adc-emblem-in 680ms var(--ease-spring) both; }
  .brand-eyebrow {
    font-size: 11px;
    letter-spacing: 0.2em;
    color: #a1a1aa;
    font-weight: 600;
    animation: adc-fade-up 520ms var(--ease-out) 240ms both;
  }
  .brand-wordmark { animation: adc-fade-up 520ms var(--ease-out) 420ms both; }
  .brand-hairline {
    width: 148px;
    height: 1px;
    background: linear-gradient(90deg, transparent, rgba(255, 255, 255, 0.45), transparent);
    animation: adc-line-grow 600ms var(--ease-out) 560ms both;
  }
  .brand-edition {
    font-size: 12.5px;
    color: #d4d4d8;
    animation: adc-fade-up 520ms var(--ease-out) 700ms both;
  }

  .sig-stage {
    width: min(940px, 100%);
    max-height: 92vh;
    display: flex;
    flex-direction: column;
    align-items: center;
    gap: 16px;
    animation: adc-fade-up 480ms var(--ease-spring) both;
  }
  .sig-top {
    width: 100%;
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 12px;
  }
  .sig-brand-lockup { display: flex; align-items: center; gap: 12px; flex-wrap: wrap; }
  .edition-pill {
    padding: 3px 9px;
    border-radius: 999px;
    border: 1px solid rgba(255, 255, 255, 0.16);
    background: rgba(255, 255, 255, 0.05);
    color: #e4e4e7;
    font-size: 11px;
    font-weight: 600;
  }
  .splash-skip {
    border: 1px solid rgba(255, 255, 255, 0.14);
    background: rgba(255, 255, 255, 0.04);
    color: #d4d4d8;
    border-radius: 7px;
    height: 30px;
    padding: 0 11px;
    font-size: 12px;
    font-weight: 500;
    cursor: pointer;
    display: inline-flex;
    align-items: center;
    gap: 6px;
    transition: background-color var(--transition-fast), color var(--transition-fast);
  }
  .splash-skip:hover { background: rgba(255, 255, 255, 0.1); color: #ffffff; }

  .sig-hero { text-align: center; }
  .sig-hero h1 { margin: 0; font-size: clamp(22px, 3vw, 30px); font-weight: 700; letter-spacing: -0.025em; }
  .sig-hero p { margin: 6px 0 0; font-size: 13.5px; color: #a1a1aa; }

  .wall-card {
    position: relative;
    overflow: hidden;
    padding: 8px;
    border-radius: 12px;
    border: 1px solid rgba(255, 255, 255, 0.24);
    background: #ffffff;
    box-shadow: 0 28px 70px rgba(0, 0, 0, 0.65);
    cursor: zoom-in;
    transition: transform var(--transition-base), box-shadow var(--transition-base);
    animation: adc-card-lift 560ms var(--ease-spring) 100ms both;
  }
  .wall-card:hover { transform: translateY(-2px) scale(1.006); }
  .wall-card img { display: block; width: auto; max-width: 100%; max-height: 54vh; border-radius: 7px; object-fit: contain; }
  .sheen {
    position: absolute;
    inset: 0;
    background: linear-gradient(112deg, transparent 32%, rgba(255, 255, 255, 0.36) 50%, transparent 68%);
    transform: translateX(-115%);
    animation: adc-sheen 1.25s var(--ease-out) 350ms 1 forwards;
    pointer-events: none;
  }

  .viewer-wrap {
    width: 100%;
    padding: 14px;
    border-radius: 12px;
    border: 1px solid rgba(255, 255, 255, 0.14);
    background: #121215;
    color: #fafafa;
  }

  .sig-foot { width: 100%; display: flex; flex-direction: column; align-items: center; gap: 12px; }
  .progress-track { width: min(380px, 100%); height: 2px; border-radius: 999px; background: rgba(255, 255, 255, 0.12); overflow: hidden; }
  .progress-fill { width: 100%; height: 100%; background: #fafafa; transform-origin: left center; animation: adc-progress 5.2s linear forwards; }
  .progress-fill.is-paused { animation-play-state: paused; }

  .foot-actions { display: flex; align-items: center; justify-content: center; gap: 10px; flex-wrap: wrap; }
  .splash-btn {
    height: 34px;
    padding: 0 14px;
    border-radius: 8px;
    font-size: 13px;
    font-weight: 600;
    cursor: pointer;
    display: inline-flex;
    align-items: center;
    gap: 7px;
    transition: transform var(--transition-fast), background-color var(--transition-fast);
  }
  .splash-btn-ghost { border: 1px solid rgba(255, 255, 255, 0.16); background: rgba(255, 255, 255, 0.05); color: #e4e4e7; }
  .splash-btn-ghost:hover { background: rgba(255, 255, 255, 0.11); color: #ffffff; }
  .splash-btn-primary { border: 1px solid #ffffff; background: #fafafa; color: #09090b; }
  .splash-btn-primary:hover { background: #ffffff; }

  @keyframes adc-emblem-in { from { opacity: 0; transform: scale(0.84); } to { opacity: 1; transform: scale(1); } }
  @keyframes adc-halo-pulse { from { opacity: 0; transform: scale(0.75); } to { opacity: 1; transform: scale(1); } }
  @keyframes adc-fade-up { from { opacity: 0; transform: translateY(10px); } to { opacity: 1; transform: translateY(0); } }
  @keyframes adc-line-grow { from { opacity: 0; transform: scaleX(0); } to { opacity: 1; transform: scaleX(1); } }
  @keyframes adc-card-lift { from { opacity: 0; transform: translateY(18px) scale(0.95); } to { opacity: 1; transform: translateY(0) scale(1); } }
  @keyframes adc-sheen { from { transform: translateX(-115%); } to { transform: translateX(115%); } }
  @keyframes adc-progress { from { transform: scaleX(0); } to { transform: scaleX(1); } }

  @media (prefers-reduced-motion: reduce) {
    .adc-splash, .orbital-halo, .brand-emblem, .brand-eyebrow, .brand-wordmark, .brand-hairline, .brand-edition, .sig-stage, .wall-card, .sheen {
      animation: none !important;
      transition: none !important;
    }
  }
</style>
