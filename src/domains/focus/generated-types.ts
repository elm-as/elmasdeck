// Généré automatiquement depuis src-tauri/src/focus via ts-rs. Ne pas éditer à la main.

export type FocusSessionStatus = "completed" | "interrupted";

export type FocusSessionRecord = { id: string, projectKey: string, issueId: string | null, issueIdentifier: string, title: string, presetMinutes: number, elapsedSeconds: number, status: FocusSessionStatus, notes: string, startedAt: string, endedAt: string, };

export type LogFocusSessionInput = { projectKey: string, issueId: string | null, issueIdentifier: string, title: string, presetMinutes: number, elapsedSeconds: number, status: FocusSessionStatus, notes: string, startedAt: string | null, };

export type FocusSummary = { todayMinutes: number, totalMinutes: number, todaySessions: number, streakDays: number, recentSessions: Array<FocusSessionRecord>, };
