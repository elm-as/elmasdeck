export type ToastTone = "neutral" | "ok" | "warn" | "danger";

export interface ToastInput {
  title: string;
  description?: string;
  tone?: ToastTone;
  durationMs?: number;
}

export interface ToastItem {
  id: string;
  title: string;
  description: string;
  tone: ToastTone;
  durationMs: number;
  paused: boolean;
}

const DEFAULT_DURATION_MS = 4500;

/**
 * Store réactif des notifications toast avec gestion de pause au focus/survol
 * et annonce accessible via `lastAnnouncement`.
 */
export class ToastController {
  items = $state<ToastItem[]>([]);
  lastAnnouncement = $state("");
  private timers = new Map<string, ReturnType<typeof setTimeout>>();
  private sequence = 0;

  push(input: ToastInput): string {
    this.sequence += 1;
    const id = `toast-${this.sequence}`;
    const durationMs = input.durationMs ?? DEFAULT_DURATION_MS;
    const item: ToastItem = {
      id,
      title: input.title,
      description: input.description ?? "",
      tone: input.tone ?? "neutral",
      durationMs,
      paused: false,
    };

    this.items = [...this.items.slice(-3), item];
    this.lastAnnouncement = item.description ? `${item.title}. ${item.description}` : item.title;
    this.announceToScreenReader(this.lastAnnouncement);
    this.scheduleDismiss(id, durationMs);
    return id;
  }

  dismiss(id: string): void {
    this.clearTimer(id);
    this.items = this.items.filter((item) => item.id !== id);
  }

  pause(id: string): void {
    this.clearTimer(id);
    this.items = this.items.map((item) => (item.id === id ? { ...item, paused: true } : item));
  }

  resume(id: string): void {
    const target = this.items.find((item) => item.id === id);
    if (!target) return;
    this.items = this.items.map((item) => (item.id === id ? { ...item, paused: false } : item));
    this.scheduleDismiss(id, target.durationMs);
  }

  clear(): void {
    for (const id of this.timers.keys()) {
      this.clearTimer(id);
    }
    this.items = [];
  }

  private scheduleDismiss(id: string, durationMs: number): void {
    if (durationMs <= 0) return;
    this.clearTimer(id);
    const timer = setTimeout(() => this.dismiss(id), durationMs);
    this.timers.set(id, timer);
  }

  private clearTimer(id: string): void {
    const existing = this.timers.get(id);
    if (existing) {
      clearTimeout(existing);
      this.timers.delete(id);
    }
  }

  private announceToScreenReader(message: string): void {
    if (typeof document === "undefined") return;
    const docWithNotify = document as Document & { ariaNotify?: (msg: string) => void };
    if (typeof docWithNotify.ariaNotify === "function") {
      docWithNotify.ariaNotify(message);
    }
  }
}
