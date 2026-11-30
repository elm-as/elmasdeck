export type ProjectStatus = "active" | "live" | "paused" | "idea";
export type TodoPriority = "high" | "normal";
export type TodoStage = "todo" | "in_progress" | "review" | "done";

export interface ProjectTodo {
  id: string;
  title: string;
  done: boolean;
  dueDate: string | null;
  priority: TodoPriority;
  stage?: TodoStage;
}

export interface ProjectVideo {
  id: string;
  youtubeId: string;
  url: string;
  title: string;
}

export interface ProjectPhoto {
  id: string;
  src: string;
  caption: string;
}

export interface ProjectMeta {
  summary: string;
  status: ProjectStatus;
  dueDate: string | null;
  coverImage: string | null;
  accentColor: string | null;
  todos: ProjectTodo[];
  videos: ProjectVideo[];
  photos: ProjectPhoto[];
}

export interface StudioData {
  projects: Record<string, ProjectMeta>;
}

export interface UpcomingTaskItem {
  projectId: string;
  projectName: string;
  todo: ProjectTodo;
}
