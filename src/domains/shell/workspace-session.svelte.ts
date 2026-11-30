import { buildAdminPortalEntries, buildAdminUrl, probeAdminUrls } from "../admin-portal/admin-portal-service";
import type { AdminProbeResult } from "../admin-portal/admin-portal-types";
import { fetchCloudOverview } from "../cloud/cloud-service";
import type { CloudOverview } from "../cloud/cloud-types";
import { checkSitesHealth, fetchActivePorts } from "../health/health-service";
import type { ActivePort, SiteHealth } from "../health/health-types";
import { fetchWorkspaceProjects } from "../inventory/inventory-service";
import type { ProjectEntry } from "../inventory/inventory-types";
import { fetchNetlifyOverview, mapLocalProjectsBySiteId, resolveSiteLiveUrl } from "../netlify/netlify-service";
import type { NetlifyOverview } from "../netlify/netlify-types";
import { DEFAULT_ENABLED_MODULES, type EnabledModulesDto } from "../settings/settings-types";

/**
 * Owns everything scanned or fetched about the workspace: local projects, Netlify sites,
 * cloud services, HTTP health, local ports and /admin probes.
 */
export class WorkspaceSession {
  projects = $state<ProjectEntry[]>([]);
  netlify = $state<NetlifyOverview | null>(null);
  cloud = $state<CloudOverview | null>(null);
  healthChecks = $state<SiteHealth[]>([]);
  activePorts = $state<ActivePort[]>([]);
  adminProbes = $state<AdminProbeResult[]>([]);
  isLoading = $state(false);
  isRefreshingCloud = $state(false);
  isCheckingHealth = $state(false);
  isProbingAdmins = $state(false);

  localBySiteId = $derived(mapLocalProjectsBySiteId(this.projects));
  healthByUrl = $derived(new Map(this.healthChecks.map((h) => [h.url, h])));
  adminPortals = $derived(
    buildAdminPortalEntries({
      sites: this.netlify?.sites ?? [],
      localBySiteId: this.localBySiteId,
      healthByUrl: this.healthByUrl,
      probesByUrl: new Map(this.adminProbes.map((p) => [p.adminUrl, p])),
    }),
  );
  detectedAdminCount = $derived(
    this.adminPortals.filter((p) => p.detectedLocally || p.probe?.reachable).length,
  );

  #reportError: (message: string) => void;
  #refreshSeq = 0;
  #cloudSeq = 0;
  #netlifySeq = 0;

  constructor(reportError: (message: string) => void) {
    this.#reportError = reportError;
  }

  async refreshAll(
    rootPath: string,
    enabledModules: EnabledModulesDto = DEFAULT_ENABLED_MODULES,
  ): Promise<void> {
    const seq = ++this.#refreshSeq;
    const cloudSeq = ++this.#cloudSeq;
    const netlifySeq = ++this.#netlifySeq;
    this.isLoading = true;
    this.isRefreshingCloud = false;
    this.isCheckingHealth = false;
    this.isProbingAdmins = false;
    try {
      const [projects, netlify, cloud] = await Promise.all([
        fetchWorkspaceProjects(rootPath),
        enabledModules.netlify ? fetchNetlifyOverview() : Promise.resolve(null),
        enabledModules.cloud ? fetchCloudOverview().catch(() => null) : Promise.resolve(null),
      ]);
      if (seq !== this.#refreshSeq) return;
      this.projects = projects;
      if (netlifySeq === this.#netlifySeq) this.netlify = netlify;
      if (cloudSeq === this.#cloudSeq) this.cloud = cloud;
      await this.#refreshSecondary(seq, enabledModules);
    } catch (err) {
      if (seq === this.#refreshSeq) this.#reportError(String(err));
    } finally {
      if (seq === this.#refreshSeq) this.isLoading = false;
    }
  }

  async #refreshSecondary(seq: number, enabledModules: EnabledModulesDto): Promise<void> {
    if (enabledModules.netlify) {
      await Promise.all([this.runHealthChecks(seq), this.runAdminProbes(seq)]);
      return;
    }
    this.isCheckingHealth = false;
    this.isProbingAdmins = false;
    const ports = await fetchActivePorts();
    if (seq !== this.#refreshSeq) return;
    this.healthChecks = [];
    this.activePorts = ports;
    this.adminProbes = [];
  }

  async refreshCloud(): Promise<void> {
    const refreshSeq = this.#refreshSeq;
    const cloudSeq = ++this.#cloudSeq;
    this.isRefreshingCloud = true;
    try {
      const cloud = await fetchCloudOverview();
      if (refreshSeq !== this.#refreshSeq || cloudSeq !== this.#cloudSeq) return;
      this.cloud = cloud;
    } catch (err) {
      if (refreshSeq === this.#refreshSeq && cloudSeq === this.#cloudSeq) {
        this.#reportError(String(err));
      }
    } finally {
      if (refreshSeq === this.#refreshSeq && cloudSeq === this.#cloudSeq) {
        this.isRefreshingCloud = false;
      }
    }
  }

  clearWorkspaceData(): void {
    this.#refreshSeq += 1;
    this.#cloudSeq += 1;
    this.#netlifySeq += 1;
    this.projects = [];
    this.netlify = null;
    this.cloud = null;
    this.healthChecks = [];
    this.activePorts = [];
    this.adminProbes = [];
    this.isLoading = false;
    this.isCheckingHealth = false;
    this.isProbingAdmins = false;
    this.isRefreshingCloud = false;
  }

  clearNetlifyData(): void {
    this.#netlifySeq += 1;
    this.netlify = null;
    this.healthChecks = [];
    this.adminProbes = [];
    this.isCheckingHealth = false;
    this.isProbingAdmins = false;
  }

  clearCloudData(): void {
    this.#cloudSeq += 1;
    this.cloud = null;
    this.isRefreshingCloud = false;
  }

  async runHealthChecks(expectedSeq = this.#refreshSeq): Promise<void> {
    const netlifySeq = this.#netlifySeq;
    this.isCheckingHealth = true;
    try {
      const urls = this.#liveUrls();
      const [checks, ports] = await Promise.all([checkSitesHealth(urls), fetchActivePorts()]);
      if (expectedSeq !== this.#refreshSeq || netlifySeq !== this.#netlifySeq) return;
      this.healthChecks = checks;
      this.activePorts = ports;
    } catch (err) {
      if (expectedSeq === this.#refreshSeq && netlifySeq === this.#netlifySeq) {
        this.#reportError(String(err));
      }
    } finally {
      if (expectedSeq === this.#refreshSeq && netlifySeq === this.#netlifySeq) {
        this.isCheckingHealth = false;
      }
    }
  }

  async runAdminProbes(expectedSeq = this.#refreshSeq): Promise<void> {
    const netlifySeq = this.#netlifySeq;
    this.isProbingAdmins = true;
    try {
      const candidates = (this.netlify?.sites ?? [])
        .map((site) => {
          const live = resolveSiteLiveUrl(site);
          if (!live.startsWith("http")) return null;
          return buildAdminUrl(live, this.localBySiteId.get(site.id)?.adminPath ?? "/admin");
        })
        .filter((url): url is string => url !== null);
      const probes = await probeAdminUrls(candidates);
      if (expectedSeq !== this.#refreshSeq || netlifySeq !== this.#netlifySeq) return;
      this.adminProbes = probes;
    } catch (err) {
      if (expectedSeq === this.#refreshSeq && netlifySeq === this.#netlifySeq) {
        this.#reportError(String(err));
      }
    } finally {
      if (expectedSeq === this.#refreshSeq && netlifySeq === this.#netlifySeq) {
        this.isProbingAdmins = false;
      }
    }
  }

  #liveUrls(): string[] {
    return (this.netlify?.sites ?? []).map(resolveSiteLiveUrl).filter((u) => u.startsWith("http"));
  }
}
