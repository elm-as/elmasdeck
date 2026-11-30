import { invoke } from "@tauri-apps/api/core";

export type EmbeddedSlot = "main" | "drawer";

export interface ViewBounds {
  x: number;
  y: number;
  width: number;
  height: number;
}

export interface MountViewParams {
  viewId: string;
  url: string;
  bounds: ViewBounds;
  slot?: EmbeddedSlot;
  zoom?: number;
}

export interface ResizeViewParams {
  viewId: string;
  bounds: ViewBounds;
  slot?: EmbeddedSlot;
  zoom?: number;
}

/**
 * Mounts or shows a native child webview inside a named slot (`main` or `drawer`).
 */
export async function mountEmbeddedView(params: MountViewParams): Promise<void> {
  await invoke("mount_embedded_view", { request: params });
}

/**
 * Moves/resizes an active embedded webview, optionally changing its zoom factor.
 */
export async function resizeEmbeddedView(params: ResizeViewParams): Promise<void> {
  await invoke("resize_embedded_view", {
    request: { slot: "main", ...params },
  });
}

/**
 * Navigates an already-mounted embedded webview to a new URL.
 */
export async function navigateEmbeddedView(
  viewId: string,
  url: string,
  slot: EmbeddedSlot = "main",
): Promise<void> {
  await invoke("navigate_embedded_view", { viewId, url, slot });
}

/**
 * Hides embedded webviews for a specific slot, or all slots if omitted.
 */
export async function hideAllEmbeddedViews(slot?: EmbeddedSlot): Promise<void> {
  await invoke("hide_all_embedded_views", { slot: slot ?? null });
}

/**
 * Closes an embedded webview and frees its process resources.
 */
export async function closeEmbeddedView(
  viewId: string,
  slot: EmbeddedSlot = "main",
): Promise<void> {
  await invoke("close_embedded_view", { viewId, slot });
}

/**
 * Reads the on-screen rectangle of an element, or null while it is not laid out yet.
 */
export function readElementBounds(element: HTMLElement | null): ViewBounds | null {
  if (!element) return null;
  const rect = element.getBoundingClientRect();
  if (rect.width < 40 || rect.height < 40) return null;
  return {
    x: Math.round(rect.left),
    y: Math.round(rect.top),
    width: Math.round(rect.width),
    height: Math.round(rect.height),
  };
}
