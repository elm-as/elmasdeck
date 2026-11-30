export type IdeTarget = "agy" | "code" | "cursor";

export interface RunningProcess {
  projectId: string;
  pid: number;
  command: string;
}

export interface RunnerLogLine {
  projectId: string;
  stream: "stdout" | "stderr";
  line: string;
  timestamp: string;
}

export interface RunnerExitEvent {
  projectId: string;
  code: number | null;
}
