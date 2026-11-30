export interface FocusPreset {
  readonly id: "sprint" | "deep" | "flow" | "break";
  readonly label: string;
  readonly minutes: number;
  readonly subtitle: string;
}

export const FOCUS_PRESETS: readonly FocusPreset[] = [
  { id: "sprint", label: "15m", minutes: 15, subtitle: "Sprint rapide" },
  { id: "deep", label: "25m", minutes: 25, subtitle: "Deep Work" },
  { id: "flow", label: "50m", minutes: 50, subtitle: "Flow profond" },
  { id: "break", label: "5m", minutes: 5, subtitle: "Pause courte" },
];

/**
 * Formate un compte à rebours en `MM:SS` pour l'affichage tabulaire du Cockpit Focus.
 */
export function formatFocusClock(totalSeconds: number): string {
  const safe = Math.max(0, Math.floor(totalSeconds));
  const mins = Math.floor(safe / 60);
  const secs = safe % 60;
  return `${String(mins).padStart(2, "0")}:${String(secs).padStart(2, "0")}`;
}

/**
 * Calcule le `stroke-dashoffset` d'un anneau SVG selon une progression normalisée (`0..1`).
 */
export function computeRingDashOffset(progress: number, circumference: number): number {
  const clamped = Math.min(1, Math.max(0, Number.isFinite(progress) ? progress : 0));
  return circumference * (1 - clamped);
}

/**
 * Formate un cumul de minutes Focus en libellé compact (`45 min`, `1h 20m`).
 */
export function formatFocusDurationMinutes(minutes: number): string {
  const safe = Math.max(0, Math.round(minutes));
  if (safe < 60) return `${safe} min`;
  const hours = Math.floor(safe / 60);
  const rem = safe % 60;
  return rem === 0 ? `${hours} h` : `${hours}h ${String(rem).padStart(2, "0")}m`;
}
