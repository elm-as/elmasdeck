// Généré automatiquement depuis src-tauri/src/calendar via ts-rs. Ne pas éditer à la main.

export type BookingStatus = "confirmed" | "pending" | "cancelled";

export type EventTypeRecord = { id: string, slug: string, title: string, description: string, durationMinutes: number, location: string, projectKey: string, isActive: boolean, createdAt: string, };

export type BookingRecord = { id: string, eventTypeId: string | null, projectKey: string, title: string, dateIso: string, startTime: string, endTime: string, durationMinutes: number, status: BookingStatus, attendeeName: string, attendeeContact: string, location: string, notes: string, createdAt: string, };

export type AvailabilityDayRecord = { dayOfWeek: number, enabled: boolean, startTime: string, endTime: string, };

export type CalendarSnapshot = { eventTypes: Array<EventTypeRecord>, bookings: Array<BookingRecord>, availability: Array<AvailabilityDayRecord>, };

export type CreateEventTypeInput = { title: string, description: string | null, durationMinutes: number, location: string | null, projectKey: string, };

export type CreateBookingInput = { eventTypeId: string | null, projectKey: string, title: string, dateIso: string, startTime: string, durationMinutes: number, attendeeName: string | null, attendeeContact: string | null, location: string | null, notes: string | null, };
