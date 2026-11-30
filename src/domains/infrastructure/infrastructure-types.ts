export type InfrastructureTab = "supervision" | "netlify" | "cloud" | "health" | "incidents";

export type IncidentKind = "http_error" | "network_error" | "deploy_error" | "cloud_error";

export type IncidentSeverity = "critical" | "warning";

export interface IncidentRecord {
  id: string;
  fingerprint: string;
  kind: IncidentKind;
  severity: IncidentSeverity;
  source: string;
  target: string;
  message: string;
  detectedAt: string;
  resolvedAt: string | null;
}

export type EndpointStateKind = "operational" | "http_error" | "network_error" | "unprobed";

export interface EndpointDiagnostic {
  state: EndpointStateKind;
  label: string;
  detail: string;
  statusCode: number | null;
  latencyMs: number | null;
}

export const INCIDENTS_STORAGE_KEY = "elmasdeck.incidents.v1";
