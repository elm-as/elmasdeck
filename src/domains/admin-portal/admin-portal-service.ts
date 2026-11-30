import { invoke, isTauri } from "@tauri-apps/api/core";
import type { SiteHealth } from "../health/health-types";
import type { ProjectEntry } from "../inventory/inventory-types";
import { resolveSiteLiveUrl } from "../netlify/netlify-service";
import type { NetlifySiteSummary } from "../netlify/netlify-types";
import type { AdminPortalEntry, AdminProbeResult } from "./admin-portal-types";

export interface OpenAdminWindowParams {
  siteId: string;
  siteName: string;
  adminUrl: string;
}

/**
 * Opens a site's `/admin` interface in a dedicated native Tauri desktop window.
 */
export async function openAdminWindow(params: OpenAdminWindowParams): Promise<void> {
  await invoke("open_admin_window", { request: params });
}

/**
 * Probes candidate `/admin` URLs concurrently to verify availability.
 */
export async function probeAdminUrls(urls: readonly string[]): Promise<AdminProbeResult[]> {
  if (urls.length === 0 || !isTauri()) return [];
  return invoke<AdminProbeResult[]>("probe_admin_urls", { urls: [...urls] });
}

/**
 * Builds the canonical `/admin` URL from a site's live URL and optional relative path.
 */
export function buildAdminUrl(liveUrl: string, adminPath = "/admin"): string {
  const base = liveUrl.replace(/\/+$/, "");
  const suffix = adminPath.startsWith("/") ? adminPath : `/${adminPath}`;
  return `${base}${suffix}`;
}

export interface BuildAdminPortalsInput {
  sites: readonly NetlifySiteSummary[];
  localBySiteId: ReadonlyMap<string, ProjectEntry>;
  healthByUrl: ReadonlyMap<string, SiteHealth>;
  probesByUrl: ReadonlyMap<string, AdminProbeResult>;
}

/**
 * Pure aggregation of Netlify sites with local `/admin` detection and live HTTP probe state.
 */
export function buildAdminPortalEntries(input: BuildAdminPortalsInput): AdminPortalEntry[] {
  const entries: AdminPortalEntry[] = [];

  for (const site of input.sites) {
    const liveUrl = resolveSiteLiveUrl(site);
    if (!liveUrl.startsWith("http")) continue;

    const local = input.localBySiteId.get(site.id);
    const adminUrl = buildAdminUrl(liveUrl, local?.adminPath ?? "/admin");
    const probe = input.probesByUrl.get(adminUrl) ?? null;
    const health = input.healthByUrl.get(liveUrl);

    entries.push({
      siteId: site.id,
      siteName: site.name,
      liveUrl,
      adminUrl,
      localPath: local?.path ?? null,
      localRelativePath: local?.relativePath ?? null,
      detectedLocally: local?.hasAdminRoute ?? false,
      probe,
      latencyMs: health?.latencyMs ?? null,
      siteOk: health ? health.ok : null,
    });
  }

  return entries.sort((a, b) => {
    const scoreA = (a.detectedLocally ? 2 : 0) + (a.probe?.reachable ? 1 : 0);
    const scoreB = (b.detectedLocally ? 2 : 0) + (b.probe?.reachable ? 1 : 0);
    if (scoreA !== scoreB) return scoreB - scoreA;
    return a.siteName.localeCompare(b.siteName);
  });
}
