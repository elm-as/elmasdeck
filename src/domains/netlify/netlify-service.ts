import { invoke, isTauri } from "@tauri-apps/api/core";
import type { ProjectEntry } from "../inventory/inventory-types";
import type { NetlifyDeploySummary, NetlifyOverview, NetlifySiteSummary } from "./netlify-types";

/**
 * Fetches authenticated Netlify account status and all sites from the Rust backend.
 */
export async function fetchNetlifyOverview(): Promise<NetlifyOverview> {
  if (!isTauri()) {
    return {
      account: { authenticated: false, userName: null, email: null, source: "none" },
      sites: [],
    };
  }
  return invoke<NetlifyOverview>("fetch_netlify_overview");
}

/**
 * Fetches recent deploys (including failed builds and error messages) for a site.
 */
export async function fetchSiteDeploys(siteId: string): Promise<NetlifyDeploySummary[]> {
  return invoke<NetlifyDeploySummary[]>("fetch_netlify_deploys", { siteId });
}

/**
 * Triggers a fresh production build on Netlify for the given site.
 */
export async function triggerNetlifyBuild(siteId: string): Promise<NetlifyDeploySummary> {
  return invoke<NetlifyDeploySummary>("trigger_netlify_build", { siteId });
}

/**
 * Pure helper mapping Netlify site IDs to their linked local workspace folder, if any.
 */
export function mapLocalProjectsBySiteId(
  projects: readonly ProjectEntry[],
): ReadonlyMap<string, ProjectEntry> {
  const index = new Map<string, ProjectEntry>();
  for (const project of projects) {
    if (project.netlifySiteId) {
      index.set(project.netlifySiteId, project);
    }
  }
  return index;
}

/**
 * Returns the preferred HTTPS URL for a Netlify site.
 */
export function resolveSiteLiveUrl(site: NetlifySiteSummary): string {
  return site.sslUrl && site.sslUrl.length > 0 ? site.sslUrl : site.url;
}
