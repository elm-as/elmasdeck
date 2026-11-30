import { invoke, isTauri } from "@tauri-apps/api/core";
import { buildDefaultAvailability } from "./calendar-meta";
import type {
  AvailabilityDayRecord,
  BookingRecord,
  BookingStatus,
  CalendarSnapshot,
  CreateBookingInput,
  CreateEventTypeInput,
  EventTypeRecord,
} from "./generated-types";

/**
 * Charge créneaux, rendez-vous et disponibilités depuis `workspace.sqlite`.
 */
export async function listCalendarSnapshot(projectKey?: string): Promise<CalendarSnapshot> {
  if (!isTauri()) {
    return {
      eventTypes: [],
      bookings: [],
      availability: buildDefaultAvailability(),
    };
  }
  return invoke<CalendarSnapshot>("list_calendar_snapshot", {
    projectKey: projectKey ?? null,
  });
}

/**
 * Crée un type de créneau réutilisable dans `workspace.sqlite`.
 */
export async function createCalendarEventType(
  input: CreateEventTypeInput,
): Promise<EventTypeRecord> {
  if (!isTauri()) {
    throw new Error("Création de créneau disponible uniquement dans l'application desktop.");
  }
  return invoke<EventTypeRecord>("create_calendar_event_type", { input });
}

/**
 * Active ou désactive un type de créneau existant.
 */
export async function toggleCalendarEventType(
  id: string,
  isActive: boolean,
): Promise<EventTypeRecord> {
  if (!isTauri()) {
    throw new Error("Action disponible uniquement dans l'application desktop.");
  }
  return invoke<EventTypeRecord>("toggle_calendar_event_type", { id, isActive });
}

/**
 * Supprime un type de créneau.
 */
export async function deleteCalendarEventType(id: string): Promise<void> {
  if (!isTauri()) return;
  await invoke<void>("delete_calendar_event_type", { id });
}

/**
 * Planifie un nouveau rendez-vous local dans `workspace.sqlite`.
 */
export async function createCalendarBooking(input: CreateBookingInput): Promise<BookingRecord> {
  if (!isTauri()) {
    throw new Error("Planification disponible uniquement dans l'application desktop.");
  }
  return invoke<BookingRecord>("create_calendar_booking", { input });
}

/**
 * Met à jour le statut d'un rendez-vous.
 */
export async function updateCalendarBookingStatus(
  id: string,
  status: BookingStatus,
): Promise<BookingRecord> {
  if (!isTauri()) {
    throw new Error("Mise à jour disponible uniquement dans l'application desktop.");
  }
  return invoke<BookingRecord>("update_calendar_booking_status", { id, status });
}

/**
 * Supprime définitivement un rendez-vous.
 */
export async function deleteCalendarBooking(id: string): Promise<void> {
  if (!isTauri()) return;
  await invoke<void>("delete_calendar_booking", { id });
}

/**
 * Enregistre la grille hebdomadaire des disponibilités.
 */
export async function saveCalendarAvailability(
  days: readonly AvailabilityDayRecord[],
): Promise<AvailabilityDayRecord[]> {
  if (!isTauri()) {
    throw new Error("Sauvegarde des horaires disponible uniquement dans l'application desktop.");
  }
  return invoke<AvailabilityDayRecord[]>("save_calendar_availability", { days });
}
