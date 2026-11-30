import { invoke, isTauri } from "@tauri-apps/api/core";
import type { ActivePort, SiteHealth } from "./health-types";

/**
 * Checks HTTP reachability and latency for a batch of live site URLs.
 */
export async function checkSitesHealth(urls: readonly string[]): Promise<SiteHealth[]> {
  if (urls.length === 0 || !isTauri()) return [];
  return invoke<SiteHealth[]>("check_sites_health", { urls: [...urls] });
}

/**
 * Lists local TCP listening ports (>= 1024) with their owning PID and process name.
 */
export async function fetchActivePorts(): Promise<ActivePort[]> {
  if (!isTauri()) return [];
  return invoke<ActivePort[]>("list_active_ports");
}
