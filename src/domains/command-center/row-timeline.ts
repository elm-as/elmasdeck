import { formatAbidjanDate } from "../design-system/formatters";
import type { ColumnSchema } from "../data-source/generated-types";

export interface RowTimelineStep {
  column: string;
  label: string;
  iso: string;
  formatted: string;
  tone: "neutral" | "accent" | "ok" | "warn" | "danger";
}

const MILESTONE_LABELS: ReadonlyArray<[string, string, RowTimelineStep["tone"]]> = [
  ["created_at", "Création", "accent"],
  ["funded_at", "Escrow financé", "accent"],
  ["paid_at", "Paiement confirmé", "ok"],
  ["assigned_at", "Livreur assigné", "accent"],
  ["picked_up_at", "Colis récupéré", "accent"],
  ["delivered_at", "Livré", "ok"],
  ["completed_at", "Terminé", "ok"],
  ["released_at", "Fonds libérés", "ok"],
  ["processed_at", "Traité", "ok"],
  ["verified_at", "Vérifié", "ok"],
  ["disputed_at", "Litige ouvert", "danger"],
  ["cancelled_at", "Annulé", "danger"],
  ["failed_at", "Échec", "danger"],
  ["banned_at", "Bannissement", "danger"],
  ["deleted_at", "Suppression", "warn"],
  ["updated_at", "Dernière mise à jour", "neutral"],
];

function resolveMilestoneMeta(colName: string): { label: string; tone: RowTimelineStep["tone"] } {
  const lower = colName.toLowerCase();
  const matched = MILESTONE_LABELS.find(([key]) => lower === key);
  if (matched) return { label: matched[1], tone: matched[2] };
  const clean = colName.replace(/_at$/, "").replace(/_/g, " ");
  return { label: clean.charAt(0).toUpperCase() + clean.slice(1), tone: "neutral" };
}

function isTimestampCandidate(col: ColumnSchema): boolean {
  const dt = col.dataType.toLowerCase();
  return dt.includes("timestamp") || dt.includes("date") || col.name.endsWith("_at");
}

/**
 * Extrait et ordonne chronologiquement les jalons horodatés d'une ligne (commandes, livraisons, finances).
 */
export function extractRowTimeline(
  row: Readonly<Record<string, unknown>>,
  columns: readonly ColumnSchema[],
): RowTimelineStep[] {
  const steps: Array<RowTimelineStep & { epoch: number }> = [];

  for (const col of columns) {
    if (!isTimestampCandidate(col)) continue;
    const raw = row[col.name];
    if (typeof raw !== "string" || !raw.trim()) continue;
    const epoch = Date.parse(raw);
    if (Number.isNaN(epoch)) continue;
    const meta = resolveMilestoneMeta(col.name);
    steps.push({
      column: col.name,
      label: meta.label,
      iso: raw,
      formatted: formatAbidjanDate(raw, "datetime"),
      tone: meta.tone,
      epoch,
    });
  }

  steps.sort((a, b) => a.epoch - b.epoch);
  return steps.map(({ column, label, iso, formatted, tone }) => ({
    column,
    label,
    iso,
    formatted,
    tone,
  }));
}
