<script lang="ts">
  import { flip } from "svelte/animate";
  import { fly } from "svelte/transition";
  import AppIcon from "../shell/AppIcon.svelte";
  import type { AppIconName } from "../shell/app-icons";
  import type { ToastController, ToastTone } from "./toast-store.svelte";

  interface Props {
    controller: ToastController;
  }

  let { controller }: Props = $props();

  const motionDuration = (ms: number): number =>
    typeof window !== "undefined" && window.matchMedia?.("(prefers-reduced-motion: reduce)").matches
      ? 0
      : ms;

  const TONE_ICON: Record<ToastTone, AppIconName> = {
    neutral: "info",
    ok: "check",
    warn: "alert",
    danger: "alert",
  };

  function mountPopover(node: HTMLDivElement, id: string) {
    if ("popover" in HTMLElement.prototype) {
      node.setAttribute("popover", "manual");
      try {
        node.showPopover();
      } catch {
        // Fallback silencieux si le nœud n'est pas encore connecté au top layer.
      }
    }

    const onEnter = () => controller.pause(id);
    const onLeave = () => controller.resume(id);
    node.addEventListener("mouseenter", onEnter);
    node.addEventListener("mouseleave", onLeave);

    return {
      destroy() {
        node.removeEventListener("mouseenter", onEnter);
        node.removeEventListener("mouseleave", onLeave);
        if ("popover" in HTMLElement.prototype && node.matches(":popover-open")) {
          try {
            node.hidePopover();
          } catch {
            // Déjà retiré du DOM.
          }
        }
      },
    };
  }
</script>

<div class="sr-only" aria-live="polite">{controller.lastAnnouncement}</div>

<div class="toast-region" role="region" aria-label="Notifications">
  {#each controller.items as item, index (item.id)}
    <div
      use:mountPopover={item.id}
      animate:flip={{ duration: motionDuration(180) }}
      in:fly={{ x: 18, duration: motionDuration(180) }}
      out:fly={{ x: 18, duration: motionDuration(140) }}
      role="group"
      aria-label={item.title}
      class="ds-toast toast-card tone-{item.tone}"
      style:--toast-index={index}
      onfocusin={() => controller.pause(item.id)}
      onfocusout={() => controller.resume(item.id)}
    >
      <span class="toast-icon" aria-hidden="true">
        <AppIcon name={TONE_ICON[item.tone]} size={16} />
      </span>

      <div class="toast-copy">
        <div class="toast-title">{item.title}</div>
        {#if item.description}
          <div class="toast-desc">{item.description}</div>
        {/if}
      </div>

      <button
        type="button"
        class="ds-btn ds-btn-ghost ds-btn-sm toast-close"
        onclick={() => controller.dismiss(item.id)}
        aria-label="Fermer la notification"
      >
        <AppIcon name="close" size={14} />
      </button>
    </div>
  {/each}
</div>

<style>
  .toast-region {
    position: fixed;
    right: 20px;
    bottom: 20px;
    z-index: 90;
    display: flex;
    flex-direction: column;
    gap: 10px;
    pointer-events: none;
  }

  .toast-card {
    position: fixed;
    inset: auto 20px calc(76px + (var(--toast-index, 0) * 76px)) auto;
    width: min(360px, calc(100vw - 40px));
    padding: 12px 14px;
    border-radius: 12px;
    background: var(--surface);
    border: 1px solid var(--border-strong);
    box-shadow: var(--shadow-overlay);
    display: flex;
    align-items: flex-start;
    gap: 10px;
    pointer-events: auto;
  }

  .toast-icon {
    width: 28px;
    height: 28px;
    border-radius: 8px;
    background: var(--surface-2);
    border: 1px solid var(--border);
    color: var(--muted);
    display: inline-flex;
    align-items: center;
    justify-content: center;
    flex-shrink: 0;
  }

  .tone-ok .toast-icon {
    background: var(--ok-dim);
    border-color: var(--ok-border);
    color: var(--ok-text);
  }

  .tone-warn .toast-icon {
    background: var(--warn-dim);
    border-color: var(--warn-border);
    color: var(--warn-text);
  }

  .tone-danger .toast-icon {
    background: var(--danger-dim);
    border-color: var(--danger-border);
    color: var(--danger-text);
  }

  .toast-copy {
    flex: 1;
    min-width: 0;
  }

  .toast-title {
    font-size: 13px;
    font-weight: 600;
    color: var(--text);
    line-height: 1.35;
  }

  .toast-desc {
    margin-top: 2px;
    font-size: 12px;
    color: var(--muted);
    line-height: 1.4;
  }

  .toast-close {
    width: 26px;
    height: 26px;
    padding: 0;
    flex-shrink: 0;
  }
</style>
