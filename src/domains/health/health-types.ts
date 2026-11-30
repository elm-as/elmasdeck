export interface SiteHealth {
  url: string;
  ok: boolean;
  statusCode: number | null;
  latencyMs: number | null;
  error: string | null;
}

export interface ActivePort {
  port: number;
  pid: number;
  processName: string;
  address: string;
}
