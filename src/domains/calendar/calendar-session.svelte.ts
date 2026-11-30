import { buildDefaultAvailability, toIsoDate } from "./calendar-meta";
import {
  createCalendarBooking,
  createCalendarEventType,
  deleteCalendarBooking,
  deleteCalendarEventType,
  listCalendarSnapshot,
  saveCalendarAvailability,
  toggleCalendarEventType,
  updateCalendarBookingStatus,
} from "./calendar-service";
import type {
  AvailabilityDayRecord,
  BookingRecord,
  BookingStatus,
  CreateBookingInput,
  CreateEventTypeInput,
  EventTypeRecord,
} from "./generated-types";

/**
 * État réactif Svelte 5 du module Cal.diy (Agenda, créneaux, disponibilités).
 */
export class CalendarSession {
  eventTypes = $state<EventTypeRecord[]>([]);
  bookings = $state<BookingRecord[]>([]);
  availability = $state<AvailabilityDayRecord[]>(buildDefaultAvailability());
  isLoading = $state(false);
  isMutating = $state(false);
  error = $state<string | null>(null);

  upcomingCount = $derived.by(() => {
    const todayIso = toIsoDate(new Date());
    return this.bookings.filter((b) => b.status !== "cancelled" && b.dateIso >= todayIso).length;
  });

  async refresh(projectKey?: string): Promise<void> {
    this.isLoading = true;
    this.error = null;
    try {
      const snap = await listCalendarSnapshot(projectKey);
      this.eventTypes = snap.eventTypes;
      this.bookings = snap.bookings;
      this.availability = snap.availability;
    } catch (err) {
      this.error = err instanceof Error ? err.message : String(err);
    } finally {
      this.isLoading = false;
    }
  }

  async addEventType(input: CreateEventTypeInput): Promise<EventTypeRecord | null> {
    this.isMutating = true;
    this.error = null;
    try {
      const created = await createCalendarEventType(input);
      this.eventTypes = [created, ...this.eventTypes];
      return created;
    } catch (err) {
      this.error = err instanceof Error ? err.message : String(err);
      return null;
    } finally {
      this.isMutating = false;
    }
  }

  async setEventTypeActive(id: string, isActive: boolean): Promise<void> {
    this.error = null;
    try {
      const updated = await toggleCalendarEventType(id, isActive);
      this.eventTypes = this.eventTypes.map((e) => (e.id === id ? updated : e));
    } catch (err) {
      this.error = err instanceof Error ? err.message : String(err);
    }
  }

  async removeEventType(id: string): Promise<boolean> {
    this.isMutating = true;
    this.error = null;
    try {
      await deleteCalendarEventType(id);
      this.eventTypes = this.eventTypes.filter((e) => e.id !== id);
      return true;
    } catch (err) {
      this.error = err instanceof Error ? err.message : String(err);
      return false;
    } finally {
      this.isMutating = false;
    }
  }

  async addBooking(input: CreateBookingInput): Promise<BookingRecord | null> {
    this.isMutating = true;
    this.error = null;
    try {
      const created = await createCalendarBooking(input);
      await this.refresh();
      return created;
    } catch (err) {
      this.error = err instanceof Error ? err.message : String(err);
      return null;
    } finally {
      this.isMutating = false;
    }
  }

  async setBookingStatus(id: string, status: BookingStatus): Promise<void> {
    this.error = null;
    try {
      const updated = await updateCalendarBookingStatus(id, status);
      this.bookings = this.bookings.map((b) => (b.id === id ? updated : b));
    } catch (err) {
      this.error = err instanceof Error ? err.message : String(err);
    }
  }

  async removeBooking(id: string): Promise<boolean> {
    this.isMutating = true;
    this.error = null;
    try {
      await deleteCalendarBooking(id);
      this.bookings = this.bookings.filter((b) => b.id !== id);
      return true;
    } catch (err) {
      this.error = err instanceof Error ? err.message : String(err);
      return false;
    } finally {
      this.isMutating = false;
    }
  }

  async updateAvailability(days: readonly AvailabilityDayRecord[]): Promise<boolean> {
    this.isMutating = true;
    this.error = null;
    try {
      this.availability = await saveCalendarAvailability(days);
      return true;
    } catch (err) {
      this.error = err instanceof Error ? err.message : String(err);
      return false;
    } finally {
      this.isMutating = false;
    }
  }
}
