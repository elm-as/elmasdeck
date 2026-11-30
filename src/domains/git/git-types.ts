export interface GitChangedFile {
  path: string;
  code: string;
}

export interface GitRepoStatus {
  isRepo: boolean;
  branch: string | null;
  upstream: string | null;
  ahead: number;
  behind: number;
  remoteUrl: string | null;
  changed: GitChangedFile[];
}

export interface CommitPushParams {
  path: string;
  message: string | null;
  newBranch: string | null;
}

export type RepoVisibility = "private" | "public";

export interface PublishRepoParams {
  path: string;
  repoName: string;
  visibility: RepoVisibility;
}
