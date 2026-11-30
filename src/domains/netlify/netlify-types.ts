export interface NetlifyAccountStatus {
  authenticated: boolean;
  userName: string | null;
  email: string | null;
  source: string;
}

export interface NetlifyDeploySummary {
  id: string;
  state: string;
  branch: string | null;
  title: string | null;
  errorMessage: string | null;
  createdAt: string;
  deployUrl: string | null;
}

export interface NetlifySiteSummary {
  id: string;
  name: string;
  url: string;
  sslUrl: string | null;
  adminUrl: string;
  repoUrl: string | null;
  repoBranch: string | null;
  updatedAt: string;
  publishedDeploy: NetlifyDeploySummary | null;
}

export interface NetlifyOverview {
  account: NetlifyAccountStatus;
  sites: NetlifySiteSummary[];
}
