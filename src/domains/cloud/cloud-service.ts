import { invoke, isTauri } from "@tauri-apps/api/core";
import type { CloudOverview, CloudProviderId } from "./cloud-types";

export const PROVIDER_META: Record<CloudProviderId, { label: string; placeholder: string }> = {
  render: { label: "Render", placeholder: "rnd_..." },
  railway: { label: "Railway", placeholder: "Token API Railway" },
  supabase: { label: "Supabase", placeholder: "sbp_..." },
  vercel: { label: "Vercel", placeholder: "Token Vercel" },
};

/**
 * Fetches live services across all configured cloud providers (Render, Railway, Supabase, Vercel).
 */
export async function fetchCloudOverview(): Promise<CloudOverview> {
  if (!isTauri()) return { providers: [], services: [] };
  return invoke<CloudOverview>("fetch_cloud_overview");
}

/**
 * Saves an API key locally in `%APPDATA%\ElmasDeck\secrets.json`.
 */
export async function saveCloudApiKey(provider: CloudProviderId, apiKey: string): Promise<void> {
  await invoke("save_cloud_api_key", { request: { provider, apiKey } });
}

/**
 * Triggers a new Render deploy for the given service ID.
 */
export async function triggerRenderDeploy(serviceId: string): Promise<void> {
  await invoke("trigger_render_deploy", { serviceId });
}
