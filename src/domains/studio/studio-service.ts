import { invoke, isTauri } from "@tauri-apps/api/core";
import type { ProjectEntry } from "../inventory/inventory-types";
import { diffPlainDays, formatShortDayLabel, getTodayIsoDate } from "./studio-calendar";
import type { ProjectMeta, ProjectStatus, StudioData, UpcomingTaskItem } from "./studio-types";

export const PROJECT_STATUS_META: Record<ProjectStatus, { label: string; tone: string }> = {
  active: { label: "En cours", tone: "badge-accent" },
  live: { label: "En ligne", tone: "badge-ok" },
  paused: { label: "En pause", tone: "badge-warn" },
  idea: { label: "Idée", tone: "" },
};

export function createEmptyProjectMeta(): ProjectMeta {
  return {
    summary: "",
    status: "active",
    dueDate: null,
    coverImage: null,
    accentColor: null,
    todos: [],
    videos: [],
    photos: [],
  };
}

export async function loadStudioData(): Promise<StudioData> {
  if (!isTauri()) return { projects: {} };
  return invoke<StudioData>("load_studio_data");
}

export async function saveProjectMeta(projectId: string, meta: ProjectMeta): Promise<ProjectMeta> {
  return invoke<ProjectMeta>("save_project_meta", { request: { projectId, meta } });
}

/**
 * Extracts a 11-character YouTube video ID from watch, share, shorts, or embed URLs.
 */
export function extractYoutubeId(input: string): string | null {
  const trimmed = input.trim();
  if (/^[a-zA-Z0-9_-]{11}$/.test(trimmed)) return trimmed;
  const patterns = [
    /[?&]v=([a-zA-Z0-9_-]{11})/,
    /youtu\.be\/([a-zA-Z0-9_-]{11})/,
    /youtube\.com\/shorts\/([a-zA-Z0-9_-]{11})/,
    /youtube\.com\/embed\/([a-zA-Z0-9_-]{11})/,
  ];
  for (const pattern of patterns) {
    const match = trimmed.match(pattern);
    if (match) return match[1];
  }
  return null;
}

export function youtubeThumbnailUrl(youtubeId: string): string {
  return `https://img.youtube.com/vi/${youtubeId}/hqdefault.jpg`;
}

export function youtubeEmbedUrl(youtubeId: string): string {
  return `https://www.youtube-nocookie.com/embed/${youtubeId}?autoplay=1`;
}

/**
 * Reads a local image file and downscales it to a compact JPEG data URL for fast local storage.
 */
export function compressImageFile(file: File, maxWidth = 1100): Promise<string> {
  return new Promise((resolve, reject) => {
    const reader = new FileReader();
    reader.onerror = () => reject(new Error("Lecture de l'image impossible."));
    reader.onload = () => {
      const img = new Image();
      img.onerror = () => reject(new Error("Format d'image non reconnu."));
      img.onload = () => {
        const scale = img.width > maxWidth ? maxWidth / img.width : 1;
        const canvas = document.createElement("canvas");
        canvas.width = Math.round(img.width * scale);
        canvas.height = Math.round(img.height * scale);
        const ctx = canvas.getContext("2d");
        if (!ctx) return reject(new Error("Canvas indisponible."));
        ctx.drawImage(img, 0, 0, canvas.width, canvas.height);
        resolve(canvas.toDataURL("image/jpeg", 0.84));
      };
      img.src = String(reader.result);
    };
    reader.readAsDataURL(file);
  });
}

/**
 * Collects open todos across all projects, ordered by nearest due date then high priority.
 */
export function collectUpcomingTasks(
  projects: readonly ProjectEntry[],
  metaById: Readonly<Record<string, ProjectMeta>>,
): UpcomingTaskItem[] {
  const nameById = new Map(projects.map((p) => [p.id, p.name]));
  const list: UpcomingTaskItem[] = [];

  for (const [projectId, meta] of Object.entries(metaById)) {
    const projectName = nameById.get(projectId) ?? projectId;
    for (const todo of meta.todos) {
      if (!todo.done) list.push({ projectId, projectName, todo });
    }
  }

  return list.sort((a, b) => {
    const dateA = a.todo.dueDate ?? "9999-12-31";
    const dateB = b.todo.dueDate ?? "9999-12-31";
    if (dateA !== dateB) return dateA.localeCompare(dateB);
    if (a.todo.priority !== b.todo.priority) return a.todo.priority === "high" ? -1 : 1;
    return a.todo.title.localeCompare(b.todo.title);
  });
}

export function formatDueDate(isoDate: string | null): { label: string; overdue: boolean; soon: boolean } {
  if (!isoDate) return { label: "", overdue: false, soon: false };
  const diffDays = diffPlainDays(isoDate, getTodayIsoDate());
  if (diffDays === null) return { label: isoDate, overdue: false, soon: false };

  if (diffDays < 0) return { label: `En retard (${Math.abs(diffDays)} j)`, overdue: true, soon: false };
  if (diffDays === 0) return { label: "Aujourd'hui", overdue: false, soon: true };
  if (diffDays === 1) return { label: "Demain", overdue: false, soon: true };
  return {
    label: formatShortDayLabel(isoDate),
    overdue: false,
    soon: diffDays <= 3,
  };
}
