export type CloudProviderId = "render" | "railway" | "supabase" | "vercel";

export interface CloudServiceItem {
  id: string;
  provider: CloudProviderId;
  name: string;
  kind: string;
  status: string;
  ok: boolean;
  url: string | null;
  region: string | null;
  dashboardUrl: string | null;
  canRedeploy: boolean;
}

export interface ProviderConnection {
  provider: CloudProviderId;
  configured: boolean;
  count: number;
  error: string | null;
}

export interface CloudOverview {
  providers: ProviderConnection[];
  services: CloudServiceItem[];
}
