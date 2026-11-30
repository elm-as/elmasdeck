import { toIsoDate } from "../calendar/calendar-meta";
import type { CalendarSession } from "../calendar/calendar-session.svelte";
import type { ToastController } from "../design-system/toast-store.svelte";
import type { DocsSession } from "../docs/docs-session.svelte";
import type { IssueRecord } from "../issues/generated-types";
import type { IssuesSession } from "../issues/issues-session.svelte";
import type { ActiveSection } from "./navigation-types";

export interface WorkspaceBridgeContext {
  docs: DocsSession;
  calendar: CalendarSession;
  issues: IssuesSession;
  toasts: ToastController;
  navigateSection: (section: ActiveSection) => void;
}

export interface WorkspaceBridgeHost {
  docs: DocsSession;
  calendar: CalendarSession;
  issues: IssuesSession;
  toasts: ToastController;
  navigateSection: (section: ActiveSection) => void;
}

/**
 * Fabrique l'objet de passerelles cross-modules pour `AppShellController` sans alourdir le shell.
 */
export function createWorkspaceBridges(host: WorkspaceBridgeHost) {
  const ctx: WorkspaceBridgeContext = {
    docs: host.docs,
    calendar: host.calendar,
    issues: host.issues,
    toasts: host.toasts,
    navigateSection: (sec) => host.navigateSection(sec),
  };
  return {
    createSpecDoc: (issue: IssueRecord) => createSpecDocFromIssue(ctx, issue),
    scheduleIssue: (issue: IssueRecord) => scheduleIssueInCalendar(ctx, issue),
    promoteTodo: (input: PromoteDocTodoInput) => promoteDocTodoToIssue(ctx, input),
    completeIssue: async (issueId: string) => {
      await ctx.issues.moveState(issueId, "done");
    },
    appendIssueNotes: async (issueId: string, notes: string) => {
      const current = ctx.issues.issues.find((i) => i.id === issueId);
      if (!current) return;
      const merged = current.description.trim()
        ? `${current.description.trim()}\n\n[Focus]\n${notes}`
        : notes;
      await ctx.issues.update({
        id: issueId,
        title: null,
        description: merged,
        state: null,
        priority: null,
        cycleId: null,
        clearCycle: null,
        labels: null,
        dueDate: null,
        clearDueDate: null,
        position: null,
      });
    },
  };
}

/**
 * Crée une page AppFlowy structurée à partir d'une tâche Plane et ouvre l'éditeur Docs.
 */
export async function createSpecDocFromIssue(
  ctx: WorkspaceBridgeContext,
  issue: IssueRecord,
): Promise<void> {
  const title = `Spec · ${issue.identifier} — ${issue.title}`;
  const created = await ctx.docs.createPage({
    parentId: null,
    projectKey: issue.projectKey,
    title,
    icon: "file-text",
  });
  if (!created) return;

  await ctx.docs.saveBlocks({
    pageId: created.page.id,
    blocks: [
      { id: null, blockType: "heading2", content: "Contexte & objectif", checked: false },
      {
        id: null,
        blockType: "paragraph",
        content: issue.description.trim() || `Spécification technique liée à ${issue.identifier}.`,
        checked: false,
      },
      { id: null, blockType: "heading2", content: "Plan d'exécution", checked: false },
      { id: null, blockType: "todo", content: "Implémenter et tester le comportement nominal", checked: false },
      { id: null, blockType: "todo", content: "Valider les cas limites et documenter", checked: false },
    ],
  });
  ctx.navigateSection("docs");
  ctx.toasts.push({ tone: "ok", title: "Spec Doc créée", description: title });
}

/**
 * Bloque un créneau Deep Work de 60 min dans l'Agenda Cal.diy pour une tâche Plane.
 */
export async function scheduleIssueInCalendar(
  ctx: WorkspaceBridgeContext,
  issue: IssueRecord,
): Promise<void> {
  const dateIso = issue.dueDate?.trim() || toIsoDate(new Date());
  const created = await ctx.calendar.addBooking({
    eventTypeId: null,
    projectKey: issue.projectKey,
    title: `[${issue.identifier}] ${issue.title}`,
    dateIso,
    startTime: "10:00",
    durationMinutes: 60,
    attendeeName: "Session personnelle",
    attendeeContact: null,
    location: "ElmasDeck · Focus",
    notes: issue.description.trim() || `Bloc de travail planifié depuis ${issue.identifier}.`,
  });
  if (!created) return;
  ctx.toasts.push({
    tone: "ok",
    title: "Créneau bloqué dans Agenda",
    description: `${created.dateIso} · ${created.startTime} – ${created.endTime}`,
  });
}

export interface PromoteDocTodoInput {
  projectKey: string;
  content: string;
  docTitle: string;
}

/**
 * Convertit une case à cocher d'un document AppFlowy en véritable tâche Plane.
 */
export async function promoteDocTodoToIssue(
  ctx: WorkspaceBridgeContext,
  input: PromoteDocTodoInput,
): Promise<void> {
  const cleanTitle = input.content.trim();
  if (!cleanTitle) return;
  const created = await ctx.issues.create({
    projectKey: input.projectKey || "Personnel",
    title: cleanTitle,
    description: `Créée depuis le document « ${input.docTitle || "Sans titre"} »`,
    state: "todo",
    priority: "medium",
    cycleId: null,
    labels: ["docs"],
    dueDate: null,
  });
  if (!created) return;
  ctx.toasts.push({
    tone: "ok",
    title: `${created.identifier} créée dans Tâches`,
    description: created.title,
  });
}
