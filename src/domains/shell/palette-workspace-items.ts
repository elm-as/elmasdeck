import { toIsoDate } from "../calendar/calendar-meta";
import type { BookingRecord } from "../calendar/generated-types";
import type { DocPageSummary } from "../docs/generated-types";
import type { IssueRecord } from "../issues/generated-types";
import type { PaletteItem } from "./command-palette-items";
import type { ActiveSection } from "./navigation-types";

export interface WorkspacePaletteOptions {
  issues?: readonly IssueRecord[];
  docPages?: readonly DocPageSummary[];
  bookings?: readonly BookingRecord[];
  onSelectSection?: (section: ActiveSection) => void;
  onOpenDocPage?: (pageId: string) => void;
  onCreateDocPage?: () => void;
  onOpenTribute?: () => void;
  onShellAction?: (id: "focus" | "capture") => void;
}

/**
 * Indexe les tâches ouvertes, pages Docs, créneaux Agenda et actions rapides dans Ctrl+K.
 */
export function appendWorkspacePaletteItems(
  items: PaletteItem[],
  opts: WorkspacePaletteOptions,
): void {
  items.push({
    id: "action-new-doc",
    group: "actions",
    groupLabel: "Actions & Workspaces",
    kindTag: "Créer",
    label: "Nouvelle page Doc (AppFlowy)",
    icon: "file-text",
    keywords: "nouvelle page doc note wiki appflowy creer",
    onSelect: () => opts.onCreateDocPage?.(),
  });

  if (opts.onShellAction) {
    items.push(
      {
        id: "action-focus-cockpit",
        group: "actions",
        groupLabel: "Actions & Workspaces",
        kindTag: "Focus",
        label: "Mode Focus · Cockpit Deep Work",
        shortcut: "Ctrl+Shift+F",
        icon: "clock",
        keywords: "focus deep work pomodoro timer minuteur cockpit",
        onSelect: () => opts.onShellAction?.("focus"),
      },
      {
        id: "action-quick-capture",
        group: "actions",
        groupLabel: "Actions & Workspaces",
        kindTag: "Capture",
        label: "Capture rapide · Tâche / Doc / RDV",
        shortcut: "Ctrl+Shift+N",
        icon: "plus",
        keywords: "capture rapide creer tache doc rdv issue agenda",
        onSelect: () => opts.onShellAction?.("capture"),
      },
    );
  }

  if (opts.onOpenTribute) {
    items.push({
      id: "action-adc-tribute",
      group: "actions",
      groupLabel: "Actions & Workspaces",
      kindTag: "ADC",
      label: "Rejouer l'écran d'entrée · ADC × Anniversaire Elmas",
      hint: "Avalonia Dev Community",
      icon: "sparkles",
      keywords: "anniversaire elmas adc avalonia dev community signatures cadeau intro splash",
      onSelect: () => opts.onOpenTribute?.(),
    });
  }

  const openIssues = (opts.issues ?? []).filter(
    (i) => i.state !== "done" && i.state !== "cancelled",
  );
  for (const iss of openIssues.slice(0, 8)) {
    items.push({
      id: `issue-${iss.id}`,
      group: "workspace",
      groupLabel: "Tâches, Docs & Agenda",
      kindTag: "Tâche",
      label: `${iss.identifier} · ${iss.title}`,
      hint: iss.projectKey,
      icon: "check-circle",
      keywords: `${iss.identifier} ${iss.title} ${iss.projectKey} tache issue plane`,
      onSelect: () => opts.onSelectSection?.("issues"),
    });
  }

  for (const page of (opts.docPages ?? []).slice(0, 8)) {
    items.push({
      id: `doc-${page.id}`,
      group: "workspace",
      groupLabel: "Tâches, Docs & Agenda",
      kindTag: "Doc",
      label: page.title,
      hint: `${page.projectKey} · ${page.blockCount} blocs`,
      icon: page.isPinned ? "pin" : "file-text",
      keywords: `${page.title} ${page.projectKey} doc wiki page appflowy`,
      onSelect: () => opts.onOpenDocPage?.(page.id),
    });
  }

  const todayIso = toIsoDate(new Date());
  const upcoming = (opts.bookings ?? []).filter(
    (b) => b.status !== "cancelled" && b.dateIso >= todayIso,
  );
  for (const bk of upcoming.slice(0, 6)) {
    items.push({
      id: `booking-${bk.id}`,
      group: "workspace",
      groupLabel: "Tâches, Docs & Agenda",
      kindTag: "RDV",
      label: bk.title,
      hint: `${bk.dateIso} · ${bk.startTime} · ${bk.projectKey}`,
      icon: "calendar",
      keywords: `${bk.title} ${bk.attendeeName} ${bk.projectKey} agenda rdv cal`,
      onSelect: () => opts.onSelectSection?.("calendar"),
    });
  }
}
