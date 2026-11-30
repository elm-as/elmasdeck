export interface AdminProbeResult {
  adminUrl: string;
  reachable: boolean;
  statusCode: number | null;
}

export interface AdminPortalEntry {
  siteId: string;
  siteName: string;
  liveUrl: string;
  adminUrl: string;
  localPath: string | null;
  localRelativePath: string | null;
  detectedLocally: boolean;
  probe: AdminProbeResult | null;
  latencyMs: number | null;
  siteOk: boolean | null;
}
