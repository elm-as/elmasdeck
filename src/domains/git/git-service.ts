import { invoke } from "@tauri-apps/api/core";
import type { CommitPushParams, GitRepoStatus, PublishRepoParams } from "./git-types";

export async function fetchGitStatus(path: string): Promise<GitRepoStatus> {
  return invoke<GitRepoStatus>("git_repo_status", { path });
}

/**
 * Optionally creates a branch, commits all changes (refused if secrets are detected) and pushes.
 */
export async function commitAndPush(params: CommitPushParams): Promise<GitRepoStatus> {
  return invoke<GitRepoStatus>("git_commit_and_push", { request: params });
}

/**
 * Synchronise la branche courante avec `origin` via `git pull --rebase --autostash`.
 */
export async function pullRebase(path: string): Promise<GitRepoStatus> {
  return invoke<GitRepoStatus>("git_pull_rebase", { path });
}

/**
 * Initializes the repository if needed and publishes it on GitHub through the `gh` CLI.
 */
export async function publishRepo(params: PublishRepoParams): Promise<GitRepoStatus> {
  return invoke<GitRepoStatus>("git_publish_repo", { request: params });
}

/**
 * Turns a folder name into a GitHub-friendly repository name ("Recrut AI" → "recrut-ai").
 */
export function suggestRepoName(folderName: string): string {
  return folderName
    .normalize("NFD")
    .replace(/[\u0300-\u036f]/g, "")
    .trim()
    .toLowerCase()
    .replace(/[^a-z0-9._-]+/g, "-")
    .replace(/^-+|-+$/g, "");
}

/**
 * Short label for a porcelain status code ("M" → "modifié").
 */
export function describeChangeCode(code: string): string {
  if (code === "??") return "nouveau";
  if (code.includes("D")) return "supprimé";
  if (code.includes("R")) return "renommé";
  if (code.includes("A")) return "ajouté";
  return "modifié";
}
