import type { ProjectTodo } from "./studio-types";

export interface PlainYearMonth {
  year: number;
  month: number;
}

export interface PlainDateParts {
  year: number;
  month: number;
  day: number;
}

export interface CalendarDayCell {
  isoDate: string;
  dayNumber: number;
  inCurrentMonth: boolean;
  isToday: boolean;
  isWeekend: boolean;
  isProjectMilestone: boolean;
  todos: ProjectTodo[];
}

export interface BuildCalendarOptions {
  yearMonth: PlainYearMonth;
  todayIso: string;
  projectDueDate: string | null;
  todos: readonly ProjectTodo[];
}

export interface TodoSummaryStats {
  totalCount: number;
  openCount: number;
  doneCount: number;
  todayCount: number;
  overdueCount: number;
  unscheduledCount: number;
  completionPercent: number;
}

interface NativeTemporalPlainDate {
  year: number;
  month: number;
  day: number;
  dayOfWeek: number;
  daysInMonth: number;
  add(duration: { days?: number; months?: number }): NativeTemporalPlainDate;
  until(other: NativeTemporalPlainDate, opts?: { largestUnit: "day" }): { days: number };
  toString(): string;
}

interface NativeTemporalNamespace {
  Now: { plainDateISO(): NativeTemporalPlainDate };
  PlainDate: {
    from(item: string | { year: number; month: number; day: number }): NativeTemporalPlainDate;
  };
}

const FRENCH_MONTHS = [
  "Janvier", "Février", "Mars", "Avril", "Mai", "Juin",
  "Juillet", "Août", "Septembre", "Octobre", "Novembre", "Décembre",
];

const FRENCH_SHORT_MONTHS = [
  "janv.", "févr.", "mars", "avr.", "mai", "juin",
  "juil.", "août", "sept.", "oct.", "nov.", "déc.",
];

export const WEEKDAY_LABELS = ["Lun", "Mar", "Mer", "Jeu", "Ven", "Sam", "Dim"] as const;

function getNativeTemporal(): NativeTemporalNamespace | null {
  const candidate = (globalThis as { Temporal?: NativeTemporalNamespace }).Temporal;
  return candidate?.PlainDate ? candidate : null;
}

function pad2(val: number): string {
  return String(val).padStart(2, "0");
}

/**
 * Parses an ISO calendar string (YYYY-MM-DD) into location-agnostic integer fields without UTC Date parsing.
 */
export function parseIsoPlainDate(isoDate: string | null | undefined): PlainDateParts | null {
  if (!isoDate) return null;
  const match = /^(\d{4})-(\d{2})-(\d{2})$/.exec(isoDate.trim());
  if (!match) return null;
  const year = Number(match[1]);
  const month = Number(match[2]);
  const day = Number(match[3]);
  if (month < 1 || month > 12 || day < 1 || day > 31) return null;
  return { year, month, day };
}

export function formatPartsToIso(parts: PlainDateParts): string {
  return `${parts.year}-${pad2(parts.month)}-${pad2(parts.day)}`;
}

function daysInGregorianMonth(year: number, month: number): number {
  if (month === 2) {
    const leap = (year % 4 === 0 && year % 100 !== 0) || year % 400 === 0;
    return leap ? 29 : 28;
  }
  return [4, 6, 9, 11].includes(month) ? 30 : 31;
}

function toEpochDayNumber(parts: PlainDateParts): number {
  const y = parts.year - (parts.month <= 2 ? 1 : 0);
  const era = Math.floor(y / 400);
  const yoe = y - era * 400;
  const m = parts.month + (parts.month > 2 ? -3 : 9);
  const doy = Math.floor((153 * m + 2) / 5) + parts.day - 1;
  const doe = yoe * 365 + Math.floor(yoe / 4) - Math.floor(yoe / 100) + doy;
  return era * 146097 + doe - 719468;
}

function fromEpochDayNumber(zDays: number): PlainDateParts {
  const z = zDays + 719468;
  const era = Math.floor(z / 146097);
  const doe = z - era * 146097;
  const yoe = Math.floor((doe - Math.floor(doe / 1460) + Math.floor(doe / 36524) - Math.floor(doe / 146096)) / 365);
  const y = yoe + era * 400;
  const doy = doe - (365 * yoe + Math.floor(yoe / 4) - Math.floor(yoe / 100));
  const mp = Math.floor((5 * doy + 2) / 153);
  const day = doy - Math.floor((153 * mp + 2) / 5) + 1;
  const month = mp + (mp < 10 ? 3 : -9);
  return { year: y + (month <= 2 ? 1 : 0), month, day };
}

/**
 * Returns today's local calendar date as YYYY-MM-DD without UTC offset drift.
 */
export function getTodayIsoDate(): string {
  const temporal = getNativeTemporal();
  if (temporal) return temporal.Now.plainDateISO().toString();
  const now = new Date();
  return formatPartsToIso({
    year: now.getFullYear(),
    month: now.getMonth() + 1,
    day: now.getDate(),
  });
}

/**
 * Adds a signed day offset to a location-agnostic YYYY-MM-DD calendar date.
 */
export function addDaysToIsoDate(isoDate: string, deltaDays: number): string {
  const temporal = getNativeTemporal();
  if (temporal) {
    try {
      return temporal.PlainDate.from(isoDate).add({ days: deltaDays }).toString();
    } catch {
      // Fallback to pure Gregorian calendar arithmetic below.
    }
  }
  const parsed = parseIsoPlainDate(isoDate);
  if (!parsed) return isoDate;
  return formatPartsToIso(fromEpochDayNumber(toEpochDayNumber(parsed) + deltaDays));
}

/**
 * Computes signed calendar day difference (targetIso - referenceIso) without Date string parsing.
 */
export function diffPlainDays(targetIso: string, referenceIso: string): number | null {
  const temporal = getNativeTemporal();
  if (temporal) {
    try {
      const a = temporal.PlainDate.from(referenceIso);
      const b = temporal.PlainDate.from(targetIso);
      return a.until(b, { largestUnit: "day" }).days;
    } catch {
      return null;
    }
  }
  const target = parseIsoPlainDate(targetIso);
  const ref = parseIsoPlainDate(referenceIso);
  if (!target || !ref) return null;
  return toEpochDayNumber(target) - toEpochDayNumber(ref);
}

/**
 * Shifts a { year, month } calendar cursor forward or backward cleanly across year boundaries.
 */
export function shiftCalendarMonth(ym: PlainYearMonth, deltaMonths: number): PlainYearMonth {
  const zeroBased = ym.year * 12 + (ym.month - 1) + deltaMonths;
  const year = Math.floor(zeroBased / 12);
  const month = ((zeroBased % 12) + 12) % 12 + 1;
  return { year, month };
}

export function formatMonthYearLabel(ym: PlainYearMonth): string {
  return `${FRENCH_MONTHS[ym.month - 1] ?? ""} ${ym.year}`;
}

export function formatShortDayLabel(isoDate: string): string {
  const parsed = parseIsoPlainDate(isoDate);
  if (!parsed) return isoDate;
  return `${pad2(parsed.day)} ${FRENCH_SHORT_MONTHS[parsed.month - 1] ?? ""}`;
}

function isoWeekdayMondayZero(parts: PlainDateParts): number {
  const z = toEpochDayNumber(parts);
  return (((z + 3) % 7) + 7) % 7;
}

/**
 * Generates a Monday-first monthly calendar grid populated with each day's ordered tasks.
 */
export function buildCalendarMonthGrid(options: BuildCalendarOptions): CalendarDayCell[] {
  const { yearMonth, todayIso, projectDueDate, todos } = options;
  const firstDay: PlainDateParts = { year: yearMonth.year, month: yearMonth.month, day: 1 };
  const leadingDays = isoWeekdayMondayZero(firstDay);
  const monthLen = daysInGregorianMonth(yearMonth.year, yearMonth.month);
  const totalCells = leadingDays + monthLen > 35 ? 42 : 35;
  const startEpoch = toEpochDayNumber(firstDay) - leadingDays;

  const byDate = new Map<string, ProjectTodo[]>();
  for (const todo of todos) {
    if (!todo.dueDate) continue;
    const list = byDate.get(todo.dueDate) ?? [];
    list.push(todo);
    byDate.set(todo.dueDate, list);
  }
  for (const list of byDate.values()) {
    list.sort((a, b) => {
      if (a.done !== b.done) return a.done ? 1 : -1;
      if (a.priority !== b.priority) return a.priority === "high" ? -1 : 1;
      return a.title.localeCompare(b.title);
    });
  }

  const cells: CalendarDayCell[] = [];
  for (let i = 0; i < totalCells; i++) {
    const parts = fromEpochDayNumber(startEpoch + i);
    const isoDate = formatPartsToIso(parts);
    const weekday = i % 7;
    cells.push({
      isoDate,
      dayNumber: parts.day,
      inCurrentMonth: parts.year === yearMonth.year && parts.month === yearMonth.month,
      isToday: isoDate === todayIso,
      isWeekend: weekday >= 5,
      isProjectMilestone: Boolean(projectDueDate && isoDate === projectDueDate),
      todos: byDate.get(isoDate) ?? [],
    });
  }
  return cells;
}

/**
 * Aggregates open, due-today, overdue, unscheduled, and completed task counts.
 */
export function computeTodoStats(todos: readonly ProjectTodo[], todayIso: string): TodoSummaryStats {
  let openCount = 0;
  let doneCount = 0;
  let todayCount = 0;
  let overdueCount = 0;
  let unscheduledCount = 0;

  for (const todo of todos) {
    if (todo.done) {
      doneCount += 1;
      continue;
    }
    openCount += 1;
    if (!todo.dueDate) {
      unscheduledCount += 1;
      continue;
    }
    const diff = diffPlainDays(todo.dueDate, todayIso);
    if (diff === null) continue;
    if (diff < 0) overdueCount += 1;
    else if (diff === 0) todayCount += 1;
  }

  const totalCount = todos.length;
  const completionPercent = totalCount > 0 ? Math.round((doneCount / totalCount) * 100) : 0;
  return { totalCount, openCount, doneCount, todayCount, overdueCount, unscheduledCount, completionPercent };
}
