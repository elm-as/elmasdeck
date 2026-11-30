import { fetchSiteDeploys, triggerNetlifyBuild } from "./netlify-service";
import type { NetlifyDeploySummary, NetlifySiteSummary } from "./netlify-types";

function toMessage(err: unknown): string {
  return err instanceof Error ? err.message : String(err);
}

/**
 * State of the deploy side panel opened from the Netlify sites table.
 */
export class DeployInspectorSession {
  site = $state<NetlifySiteSummary | null>(null);
  deploys = $state<NetlifyDeploySummary[]>([]);
  isLoading = $state(false);
  isTriggering = $state(false);
  error = $state<string | null>(null);

  async open(site: NetlifySiteSummary): Promise<void> {
    this.site = site;
    this.isLoading = true;
    this.error = null;
    try {
      this.deploys = await fetchSiteDeploys(site.id);
    } catch (err) {
      this.error = toMessage(err);
      this.deploys = [];
    } finally {
      this.isLoading = false;
    }
  }

  close(): void {
    this.site = null;
  }

  async triggerBuild(siteId: string): Promise<void> {
    this.isTriggering = true;
    this.error = null;
    try {
      const created = await triggerNetlifyBuild(siteId);
      this.deploys = [created, ...this.deploys];
    } catch (err) {
      this.error = toMessage(err);
    } finally {
      this.isTriggering = false;
    }
  }
}
