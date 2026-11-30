import { invoke, isTauri } from "@tauri-apps/api/core";
import type { ProjectEntry, ProjectScopeFilter } from "./inventory-types";

/**
 * Scans the local workspace root via the Rust backend and returns discovered projects.
 */
export async function fetchWorkspaceProjects(rootPath?: string): Promise<ProjectEntry[]> {
  if (!isTauri()) return [];
  return invoke<ProjectEntry[]>("scan_workspace_projects", {
    rootPath: rootPath && rootPath.trim().length > 0 ? rootPath.trim() : null,
  });
}

/**
 * Pure filter for workspace projects by search query and scope filter.
 */
export function filterProjects(
  projects: readonly ProjectEntry[],
  query: string,
  scope: ProjectScopeFilter,
): ProjectEntry[] {
  const normalized = query.trim().toLowerCase();

  return projects.filter((project) => {
    if (!matchesScope(project, scope)) {
      return false;
    }
    if (!normalized) {
      return true;
    }
    const haystack = [
      project.name,
      project.relativePath,
      ...project.stacks,
      project.git?.branch ?? "",
    ]
      .join(" ")
      .toLowerCase();
    return haystack.includes(normalized);
  });
}

function matchesScope(project: ProjectEntry, scope: ProjectScopeFilter): boolean {
  if (scope === "all") return true;
  if (scope === "netlify") return project.netlifySiteId !== null || project.hasNetlifyToml;
  if (scope === "git") return project.git !== null;
  if (scope === "dirty") return (project.git?.dirtyCount ?? 0) > 0;
  if (scope === "runnable") return project.devCommand !== null;
  return true;
}
