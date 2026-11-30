import type { SettingsSession } from "../settings/settings-session.svelte";
import { getVisibleSections } from "./navigation-catalog";
import type { ActiveSection } from "./navigation-types";

export interface AppShortcutContext {
  settings: SettingsSession;
  isOnboardingExtraOpen: boolean;
  isFocusCockpitOpen: boolean;
  isQuickCaptureOpen: boolean;
  isNotificationsOpen: boolean;
  isCloudKeysOpen: boolean;
  isGitOpen: boolean;
  isInspectorOpen: boolean;
  isProjectSheetOpen: boolean;
  hasActiveSideApp: boolean;
  onNavigate: (section: ActiveSection) => void;
  onToggleSidebar: () => void;
  onRefresh: () => void;
  onToggleFocusCockpit: () => void;
  onToggleQuickCapture: () => void;
  closeOnboardingExtra: () => void;
  closeFocusCockpit: () => void;
  closeQuickCapture: () => void;
  closeNotifications: () => void;
  closeCloudKeys: () => void;
  closeGit: () => void;
  closeInspector: () => void;
  closeProjectSheet: () => void;
  closeSideApp: () => void;
}

function parseShortcutDigit(event: KeyboardEvent): number | null {
  if (/^[1-9]$/.test(event.key)) return Number(event.key);
  const codeMatch = /^(?:Digit|Numpad)([1-9])$/.exec(event.code);
  return codeMatch ? Number(codeMatch[1]) : null;
}

function isEditableTarget(target: EventTarget | null): boolean {
  if (!(target instanceof HTMLElement)) return false;
  return Boolean(target.closest("input, textarea, select, [contenteditable='true']"));
}

function handleEscapeShortcut(event: KeyboardEvent, ctx: AppShortcutContext): void {
  if (ctx.settings.needsOnboarding) return;
  if (ctx.isOnboardingExtraOpen) ctx.closeOnboardingExtra();
  else if (ctx.isFocusCockpitOpen) ctx.closeFocusCockpit();
  else if (ctx.isQuickCaptureOpen) ctx.closeQuickCapture();
  else if (ctx.settings.isCommandPaletteOpen) ctx.settings.closeCommandPalette();
  else if (ctx.isNotificationsOpen) ctx.closeNotifications();
  else if (ctx.settings.isSettingsOpen) ctx.settings.closeSettings();
  else if (ctx.isCloudKeysOpen) ctx.closeCloudKeys();
  else if (ctx.isGitOpen) ctx.closeGit();
  else if (ctx.isInspectorOpen) ctx.closeInspector();
  else if (ctx.isProjectSheetOpen) ctx.closeProjectSheet();
  else if (ctx.hasActiveSideApp) ctx.closeSideApp();
  else return;
  event.preventDefault();
}

/**
 * Handles global application keyboard shortcuts (Ctrl+K, Ctrl+1..6, Ctrl+B, Ctrl+,, Ctrl+R, Escape).
 */
export function handleAppShortcut(event: KeyboardEvent, ctx: AppShortcutContext): void {
  const mod = event.ctrlKey || event.metaKey;
  const keyLow = event.key.toLowerCase();

  if (mod && keyLow === "k") {
    event.preventDefault();
    if (ctx.settings.needsOnboarding || ctx.isOnboardingExtraOpen) return;
    ctx.settings.toggleCommandPalette();
    return;
  }

  if (mod && event.shiftKey && !event.altKey) {
    if (ctx.settings.needsOnboarding || ctx.isOnboardingExtraOpen) return;
    if (keyLow === "f") {
      event.preventDefault();
      ctx.onToggleFocusCockpit();
      return;
    }
    if (keyLow === "n") {
      event.preventDefault();
      ctx.onToggleQuickCapture();
      return;
    }
  }

  if (event.key === "Escape") {
    handleEscapeShortcut(event, ctx);
    return;
  }

  if (!mod || event.shiftKey || event.altKey) return;
  if (ctx.settings.hasActiveOverlay || ctx.isOnboardingExtraOpen) return;

  if (keyLow === "b" && !isEditableTarget(event.target)) {
    event.preventDefault();
    ctx.onToggleSidebar();
    return;
  }

  if (event.key === ",") {
    event.preventDefault();
    ctx.onNavigate("settings");
    return;
  }

  if (keyLow === "r") {
    event.preventDefault();
    ctx.onRefresh();
    return;
  }

  const digit = parseShortcutDigit(event);
  if (digit === null) return;
  const target = getVisibleSections(ctx.settings.enabledModules)[digit - 1];
  if (!target) return;
  event.preventDefault();
  ctx.onNavigate(target.id);
}
