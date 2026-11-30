export interface GitInfo {
  branch: string;
  dirtyCount: number;
  lastCommitMessage: string;
  lastCommitRelative: string;
}

export interface ProjectEntry {
  id: string;
  name: string;
  path: string;
  relativePath: string;
  stacks: string[];
  netlifySiteId: string | null;
  hasNetlifyToml: boolean;
  hasAdminRoute: boolean;
  adminPath: string | null;
  devCommand: string | null;
  scripts: string[];
  git: GitInfo | null;
}

export type ProjectScopeFilter = "all" | "netlify" | "git" | "dirty" | "runnable";
