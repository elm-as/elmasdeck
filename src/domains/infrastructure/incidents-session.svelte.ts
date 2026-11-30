import type { CloudOverview } from "../cloud/cloud-types";
import type { SiteHealth } from "../health/health-types";
import type { NetlifySiteSummary } from "../netlify/netlify-types";
import {
  INCIDENTS_STORAGE_KEY,
  type EndpointDiagnostic,
  type IncidentKind,
  type IncidentRecord,
  type IncidentSeverity,
} from "./infrastructure-types";

function humanizeProbeError(raw: string | null): string {
  if (!raw) return "Connexion impossible ou délai dépassé";
  if (/error sending request|dns|timed? out|connect/i.test(raw)) {
    return "Hôte injoignable ou délai réseau dépassé";
  }
  return raw;
}

/**
 * Classifies an HTTP probe into Operational, HTTP Error (4xx/5xx), Network Error, or Unprobed.
 */
export function classifyEndpointHealth(health: SiteHealth | undefined): EndpointDiagnostic {
  if (!health) {
    return {
      state: "unprobed",
      label: "En attente",
      detail: "Aucune sonde exécutée",
      statusCode: null,
      latencyMs: null,
    };
  }
  if (health.ok) {
    return {
      state: "operational",
      label: `${health.statusCode ?? 200} OK`,
      detail: health.latencyMs !== null ? `${health.latencyMs} ms` : "Opérationnel",
      statusCode: health.statusCode,
      latencyMs: health.latencyMs,
    };
  }
  if (health.statusCode !== null) {
    return {
      state: "http_error",
      label: `HTTP ${health.statusCode}`,
      detail: health.error ? humanizeProbeError(health.error) : `Réponse HTTP ${health.statusCode}`,
      statusCode: health.statusCode,
      latencyMs: health.latencyMs,
    };
  }
  return {
    state: "network_error",
    label: "Injoignable",
    detail: humanizeProbeError(health.error),
    statusCode: null,
    latencyMs: null,
  };
}

interface CandidateIncident {
  fingerprint: string;
  kind: IncidentKind;
  severity: IncidentSeverity;
  source: string;
  target: string;
  message: string;
}

export interface IncidentScanInput {
  healthChecks: readonly SiteHealth[];
  sites: readonly NetlifySiteSummary[];
  cloud: CloudOverview | null;
}

/**
 * Extracts active real incidents from HTTP probes, Netlify builds, and Cloud APIs.
 */
export function detectCurrentIncidents(input: IncidentScanInput): CandidateIncident[] {
  const found: CandidateIncident[] = [];

  for (const check of input.healthChecks) {
    if (check.ok) continue;
    const host = check.url.replace(/^https?:\/\//, "");
    if (check.statusCode !== null) {
      found.push({
        fingerprint: `http:${check.url}:${check.statusCode}`,
        kind: "http_error",
        severity: check.statusCode >= 500 ? "critical" : "warning",
        source: "Sonde HTTP",
        target: host,
        message: `Statut HTTP ${check.statusCode}${check.error ? ` (${check.error})` : ""}`,
      });
    } else {
      found.push({
        fingerprint: `net:${check.url}`,
        kind: "network_error",
        severity: "critical",
        source: "Réseau / DNS",
        target: host,
        message: humanizeProbeError(check.error),
      });
    }
  }

  for (const site of input.sites) {
    const deploy = site.publishedDeploy;
    if (deploy?.state === "error") {
      found.push({
        fingerprint: `deploy:${site.id}:${deploy.id}`,
        kind: "deploy_error",
        severity: "critical",
        source: "Netlify Build",
        target: site.name,
        message: deploy.errorMessage || "Échec du dernier déploiement de production",
      });
    }
  }

  for (const prov of input.cloud?.providers ?? []) {
    if (prov.configured && prov.error) {
      found.push({
        fingerprint: `cloud-prov:${prov.provider}`,
        kind: "cloud_error",
        severity: "warning",
        source: `API ${prov.provider}`,
        target: prov.provider,
        message: prov.error,
      });
    }
  }

  for (const svc of input.cloud?.services ?? []) {
    if (!svc.ok) {
      found.push({
        fingerprint: `cloud-svc:${svc.provider}:${svc.id}`,
        kind: "cloud_error",
        severity: "critical",
        source: svc.provider.toUpperCase(),
        target: svc.name,
        message: `État signalé : ${svc.status}`,
      });
    }
  }

  return found;
}

/**
 * Reactive store tracking active and historical infrastructure incidents in localStorage.
 */
export class IncidentsSession {
  records = $state<IncidentRecord[]>([]);

  activeIncidents = $derived(this.records.filter((r) => r.resolvedAt === null));
  resolvedIncidents = $derived(this.records.filter((r) => r.resolvedAt !== null));

  constructor() {
    this.load();
  }

  load(): void {
    if (typeof localStorage === "undefined") return;
    try {
      const raw = localStorage.getItem(INCIDENTS_STORAGE_KEY);
      if (!raw) return;
      const parsed = JSON.parse(raw);
      if (Array.isArray(parsed)) this.records = parsed.slice(0, 80);
    } catch {
      this.records = [];
    }
  }

  #persist(next: IncidentRecord[]): void {
    this.records = next.slice(0, 80);
    if (typeof localStorage === "undefined") return;
    try {
      localStorage.setItem(INCIDENTS_STORAGE_KEY, JSON.stringify(this.records));
    } catch {
      // Non-blocking storage write.
    }
  }

  /**
   * Reconciles live telemetry with stored incidents, opening new ones and resolving recovered ones.
   */
  reconcile(input: IncidentScanInput): void {
    const nowIso = new Date().toISOString();
    const candidates = detectCurrentIncidents(input);
    const activeFingerprints = new Set(candidates.map((c) => c.fingerprint));

    const updated = this.records.map((rec) => {
      if (rec.resolvedAt === null && !activeFingerprints.has(rec.fingerprint)) {
        return { ...rec, resolvedAt: nowIso };
      }
      return rec;
    });

    const stillOpen = new Set(
      updated.filter((r) => r.resolvedAt === null).map((r) => r.fingerprint),
    );

    const opened: IncidentRecord[] = candidates
      .filter((c) => !stillOpen.has(c.fingerprint))
      .map((c) => ({
        id: `${c.fingerprint}-${Date.now().toString(36)}`,
        fingerprint: c.fingerprint,
        kind: c.kind,
        severity: c.severity,
        source: c.source,
        target: c.target,
        message: c.message,
        detectedAt: nowIso,
        resolvedAt: null,
      }));

    if (opened.length > 0 || updated.some((r, idx) => r !== this.records[idx])) {
      this.#persist([...opened, ...updated]);
    }
  }

  clearResolved(): void {
    this.#persist(this.records.filter((r) => r.resolvedAt === null));
  }

  clearAll(): void {
    this.#persist([]);
  }
}
