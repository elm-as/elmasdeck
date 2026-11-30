import type { DesignBadgeTone } from "../design-system/Badge.svelte";
import type {
  AvailabilityDayRecord,
  BookingRecord,
  BookingStatus,
} from "./generated-types";

export interface CalendarGridCell {
  isoDate: string;
  dayNumber: number;
  inCurrentMonth: boolean;
  isToday: boolean;
}

export const DURATION_OPTIONS: readonly number[] = [15, 30, 45, 60, 90];

export const WEEKDAY_SHORT_LABELS: readonly string[] = [
  "Lu",
  "Ma",
  "Me",
  "Je",
  "Ve",
  "Sa",
  "Di",
];

export const WEEKDAY_NAMES: Readonly<Record<number, string>> = {
  1: "Lundi",
  2: "Mardi",
  3: "Mercredi",
  4: "Jeudi",
  5: "Vendredi",
  6: "Samedi",
  7: "Dimanche",
};

const MONTH_NAMES_FR: readonly string[] = [
  "Janvier",
  "Février",
  "Mars",
  "Avril",
  "Mai",
  "Juin",
  "Juillet",
  "Août",
  "Septembre",
  "Octobre",
  "Novembre",
  "Décembre",
];

export const BOOKING_STATUS_META: Readonly<Record<BookingStatus, { label: string; tone: DesignBadgeTone }>> = {
  confirmed: { label: "Confirmé", tone: "ok" },
  pending: { label: "En attente", tone: "warn" },
  cancelled: { label: "Annulé", tone: "neutral" },
};

/**
 * Formate une date locale en `YYYY-MM-DD` sans décalage UTC.
 */
export function toIsoDate(date: Date): string {
  const y = date.getFullYear();
  const m = String(date.getMonth() + 1).padStart(2, "0");
  const d = String(date.getDate()).padStart(2, "0");
  return `${y}-${m}-${d}`;
}

/**
 * Retourne le libellé français du mois (`Décembre 2026`).
 */
export function formatMonthTitle(year: number, monthIndex: number): string {
  const name = MONTH_NAMES_FR[((monthIndex % 12) + 12) % 12] ?? "";
  return `${name} ${year}`;
}

/**
 * Construit les 42 cellules (6 semaines, début Lundi) d'une grille mensuelle.
 */
export function buildMonthGrid(year: number, monthIndex: number): CalendarGridCell[] {
  const firstOfMonth = new Date(year, monthIndex, 1);
  const jsDay = firstOfMonth.getDay();
  const mondayOffset = (jsDay + 6) % 7;
  const start = new Date(year, monthIndex, 1 - mondayOffset);
  const todayIso = toIsoDate(new Date());

  const cells: CalendarGridCell[] = [];
  for (let i = 0; i < 42; i++) {
    const cellDate = new Date(start.getFullYear(), start.getMonth(), start.getDate() + i);
    const isoDate = toIsoDate(cellDate);
    cells.push({
      isoDate,
      dayNumber: cellDate.getDate(),
      inCurrentMonth: cellDate.getMonth() === monthIndex,
      isToday: isoDate === todayIso,
    });
  }
  return cells;
}

function parseMinutes(hhmm: string): number {
  const [hStr, mStr] = hhmm.split(":");
  const h = Number(hStr);
  const m = Number(mStr);
  if (Number.isNaN(h) || Number.isNaN(m)) return 0;
  return h * 60 + m;
}

function formatMinutes(total: number): string {
  const h = Math.floor(total / 60);
  const m = total % 60;
  return `${String(h).padStart(2, "0")}:${String(m).padStart(2, "0")}`;
}

/**
 * Retourne la disponibilité par défaut Mon-Fri 09:00-18:00 pour le fallback non-Tauri.
 */
export function buildDefaultAvailability(): AvailabilityDayRecord[] {
  return [1, 2, 3, 4, 5, 6, 7].map((dayOfWeek) => ({
    dayOfWeek,
    enabled: dayOfWeek <= 5,
    startTime: "09:00",
    endTime: dayOfWeek <= 5 ? "18:00" : "17:00",
  }));
}

/**
 * Calcule les créneaux libres (`HH:MM`, pas de 30 min) pour une date et une durée données.
 */
export function computeAvailableSlots(params: {
  dateIso: string;
  durationMinutes: number;
  availability: readonly AvailabilityDayRecord[];
  bookings: readonly BookingRecord[];
}): string[] {
  const date = new Date(`${params.dateIso}T12:00:00`);
  if (Number.isNaN(date.getTime())) return [];
  const jsDay = date.getDay();
  const isoDay = jsDay === 0 ? 7 : jsDay;

  const dayRule = params.availability.find((d) => d.dayOfWeek === isoDay);
  if (!dayRule || !dayRule.enabled) return [];

  const windowStart = parseMinutes(dayRule.startTime);
  const windowEnd = parseMinutes(dayRule.endTime);
  const dur = Math.max(15, params.durationMinutes);
  const busy = params.bookings
    .filter((b) => b.dateIso === params.dateIso && b.status !== "cancelled")
    .map((b) => ({ start: parseMinutes(b.startTime), end: parseMinutes(b.endTime) }));

  const slots: string[] = [];
  for (let t = windowStart; t + dur <= windowEnd; t += 30) {
    const slotEnd = t + dur;
    const overlaps = busy.some((b) => t < b.end && slotEnd > b.start);
    if (!overlaps) slots.push(formatMinutes(t));
  }
  return slots;
}

/**
 * Filtre les rendez-vous par projet et recherche texte.
 */
export function filterBookings(
  bookings: readonly BookingRecord[],
  filter: { projectKey: string; search: string },
): BookingRecord[] {
  const q = filter.search.trim().toLowerCase();
  return bookings.filter((item) => {
    if (filter.projectKey !== "all" && item.projectKey !== filter.projectKey) return false;
    if (!q) return true;
    const hay = `${item.title} ${item.projectKey} ${item.attendeeName} ${item.location}`.toLowerCase();
    return hay.includes(q);
  });
}
