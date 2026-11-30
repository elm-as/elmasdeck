<script lang="ts">
  import CloudServersView from "../cloud/CloudServersView.svelte";
  import type { CloudOverview } from "../cloud/cloud-types";
  import HealthAndPortsView from "../health/HealthAndPortsView.svelte";
  import type { ActivePort, SiteHealth } from "../health/health-types";
  import type { ProjectEntry } from "../inventory/inventory-types";
  import DeployInspector from "../netlify/DeployInspector.svelte";
  import type { DeployInspectorSession } from "../netlify/deploy-inspector-session.svelte";
  import NetlifySitesView from "../netlify/NetlifySitesView.svelte";
  import type { NetlifyAccountStatus, NetlifySiteSummary } from "../netlify/netlify-types";
  import type { EnabledModulesDto } from "../settings/settings-types";
  import StatusBadge from "../shell/StatusBadge.svelte";
  import IncidentsTimelinePanel from "./IncidentsTimelinePanel.svelte";
  import InfrastructureSupervision from "./InfrastructureSupervision.svelte";
  import type { IncidentsSession } from "./incidents-session.svelte";
  import type { InfrastructureTab } from "./infrastructure-types";

  interface Props {
    activeTab: InfrastructureTab;
    enabledModules: EnabledModulesDto;
    netlifyAccount: NetlifyAccountStatus | null;
    sites: readonly NetlifySiteSummary[];
    localBySiteId: ReadonlyMap<string, ProjectEntry>;
    cloudOverview: CloudOverview | null;
    healthChecks: readonly SiteHealth[];
    healthByUrl: ReadonlyMap<string, SiteHealth>;
    activePorts: readonly ActivePort[];
    incidents: IncidentsSession;
    inspector: DeployInspectorSession;
    isLoading: boolean;
    isCheckingHealth: boolean;
    isRefreshingCloud: boolean;
    isCloudKeysOpen: boolean;
    onSelectTab: (tab: InfrastructureTab) => void;
    onCloudKeysOpenChange: (open: boolean) => void;
    onRefreshCloud: () => void;
    onRunHealthChecks: () => void;
    onOpenConsole: (title: string, url: string, group: "admin" | "cloud" | "local") => void;
    onOpenUrl: (url: string) => void;
    onOpenIde: (path: string) => void;
    onOpenFolder: (path: string) => void;
    onRunLocal: (project: ProjectEntry) => void;
  }

  let {
    activeTab, enabledModules, netlifyAccount, sites, localBySiteId, cloudOverview,
    healthChecks, healthByUrl, activePorts, incidents, inspector, isLoading,
    isCheckingHealth, isRefreshingCloud, isCloudKeysOpen, onSelectTab,
    onCloudKeysOpenChange, onRefreshCloud, onRunHealthChecks, onOpenConsole,
    onOpenUrl, onOpenIde, onOpenFolder, onRunLocal,
  }: Props = $props();

  let cloudServices = $derived(cloudOverview?.services ?? []);

  let effectiveTab = $derived.by((): InfrastructureTab => {
    if (activeTab === "netlify" && !enabledModules.netlify) return "supervision";
    if (activeTab === "cloud" && !enabledModules.cloud) return "supervision";
    return activeTab;
  });
</script>

<div class="infra-shell">
  <div class="underline-tabs" role="tablist" aria-label="Sections Infrastructure">
    <button
      type="button"
      role="tab"
      class="underline-tab"
      aria-selected={effectiveTab === "supervision"}
      onclick={() => onSelectTab("supervision")}
    >
      <span>Supervision</span>
    </button>

    {#if enabledModules.netlify}
      <button
        type="button"
        role="tab"
        class="underline-tab"
        aria-selected={effectiveTab === "netlify"}
        onclick={() => onSelectTab("netlify")}
      >
        <span>Sites Netlify</span>
        <span class="badge tabular">{sites.length}</span>
      </button>
    {/if}

    {#if enabledModules.cloud}
      <button
        type="button"
        role="tab"
        class="underline-tab"
        aria-selected={effectiveTab === "cloud"}
        onclick={() => onSelectTab("cloud")}
      >
        <span>Serveurs Cloud</span>
        <span class="badge tabular">{cloudServices.length}</span>
      </button>
    {/if}

    <button
      type="button"
      role="tab"
      class="underline-tab"
      aria-selected={effectiveTab === "health"}
      onclick={() => onSelectTab("health")}
    >
      <span>Santé HTTP & Ports</span>
      <span class="badge tabular">{activePorts.length}</span>
    </button>

    <button
      type="button"
      role="tab"
      class="underline-tab"
      aria-selected={effectiveTab === "incidents"}
      onclick={() => onSelectTab("incidents")}
    >
      <span>Incidents</span>
      {#if incidents.activeIncidents.length > 0}
        <StatusBadge tone="err" mono>{incidents.activeIncidents.length}</StatusBadge>
      {:else}
        <span class="badge tabular">0</span>
      {/if}
    </button>
  </div>

  <div class="infra-stage">
    {#if effectiveTab === "supervision"}
      <InfrastructureSupervision
        {enabledModules}
        {netlifyAccount}
        {sites}
        localLinkedCount={localBySiteId.size}
        {cloudOverview}
        {healthChecks}
        {activePorts}
        activeIncidents={incidents.activeIncidents}
        resolvedIncidentsCount={incidents.resolvedIncidents.length}
        {isCheckingHealth}
        {onSelectTab}
        onOpenCloudKeys={() => {
          onCloudKeysOpenChange(true);
          onSelectTab("cloud");
        }}
        {onRunHealthChecks}
        {onOpenConsole}
        {onOpenUrl}
      />
    {:else if effectiveTab === "netlify" && enabledModules.netlify}
      <div class="split-pane">
        <div class="split-main">
          <NetlifySitesView
            account={netlifyAccount}
            {sites}
            {localBySiteId}
            {healthByUrl}
            selectedSiteId={inspector.site?.id ?? null}
            embedded
            {isLoading}
            onSelectSite={(site) => void inspector.open(site)}
            onOpenAdmin={(site, local) =>
              onOpenConsole(
                `${site.name} Admin`,
                `${(site.sslUrl || site.url).replace(/\/+$/, "")}${local?.adminPath ?? "/admin"}`,
                "admin",
              )}
            {onOpenUrl}
            {onOpenIde}
            {onOpenFolder}
            {onRunLocal}
          />
        </div>
        {#if inspector.site}
          <DeployInspector
            site={inspector.site}
            deploys={inspector.deploys}
            isLoading={inspector.isLoading}
            isTriggeringBuild={inspector.isTriggering}
            errorMessage={inspector.error}
            onClose={() => inspector.close()}
            onTriggerBuild={(id) => void inspector.triggerBuild(id)}
            {onOpenUrl}
          />
        {/if}
      </div>
    {:else if effectiveTab === "cloud" && enabledModules.cloud}
      <CloudServersView
        {cloudOverview}
        embedded
        isLoading={isLoading || isRefreshingCloud}
        showKeys={isCloudKeysOpen}
        onKeysOpenChange={onCloudKeysOpenChange}
        {onRefreshCloud}
        onOpenExternal={onOpenUrl}
        onOpenInConsole={(title, url) => onOpenConsole(title, url, "cloud")}
      />
    {:else if effectiveTab === "health"}
      <HealthAndPortsView
        {healthChecks}
        {activePorts}
        embedded
        isChecking={isCheckingHealth}
        onRunChecks={onRunHealthChecks}
        {onOpenUrl}
        onOpenPortConsole={(title, url) => onOpenConsole(title, url, "local")}
      />
    {:else}
      <IncidentsTimelinePanel
        records={incidents.records}
        onClearResolved={() => incidents.clearResolved()}
        onRunProbes={onRunHealthChecks}
      />
    {/if}
  </div>
</div>

<style>
  .infra-shell { height: 100%; display: flex; flex-direction: column; min-height: 0; }
  .infra-stage { flex: 1; min-height: 0; display: flex; flex-direction: column; }
  .split-pane { flex: 1; min-height: 0; display: flex; }
  .split-main { flex: 1; min-width: 0; min-height: 0; }
</style>
