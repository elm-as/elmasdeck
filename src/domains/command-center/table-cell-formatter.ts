import type { ColumnSchema } from "../data-source/generated-types";
import type { DesignBadgeTone } from "../design-system/Badge.svelte";
import { formatAbidjanDate } from "../design-system/formatters";
import type { DataTableColumn } from "../design-system/table-types";
import type { ToastController } from "../design-system/toast-store.svelte";

export interface FormattedCellInfo {
  text: string;
  tooltip: string;
  isNull: boolean;
  isJson: boolean;
  badgeTone?: DesignBadgeTone;
  copyValue: string | null;
}

const PRIORITY_NAMES = new Set([
  "id",
  "name",
  "title",
  "label",
  "email",
  "phone",
  "status",
  "state",
  "role",
  "amount",
  "total",
  "price",
  "created_at",
  "updated_at",
]);

const INT_FORMATTER = new Intl.NumberFormat("fr-FR");
const DEC_FORMATTER = new Intl.NumberFormat("fr-FR", { maximumFractionDigits: 2 });

/**
 * Sélectionne les colonnes les plus lisibles par défaut lorsque la table est large.
 */
export function pickDefaultVisibleColumnKeys(
  columns: readonly ColumnSchema[],
  maxCount = 8,
): string[] {
  if (columns.length <= maxCount) return columns.map((c) => c.name);
  const scored = columns.map((col, idx) => {
    const lower = col.name.toLowerCase();
    let score = idx < 4 ? 10 : 0;
    if (col.isPrimaryKey) score += 50;
    if (PRIORITY_NAMES.has(lower)) score += 30;
    if (lower.endsWith("_at") || lower.includes("status") || lower.includes("amount")) score += 15;
    if (col.sensitivity === "excluded") score -= 100;
    return { name: col.name, score, idx };
  });
  scored.sort((a, b) => b.score - a.score || a.idx - b.idx);
  const chosen = new Set(scored.slice(0, maxCount).map((s) => s.name));
  return columns.filter((c) => chosen.has(c.name)).map((c) => c.name);
}

function inferStatusTone(raw: string): DesignBadgeTone | undefined {
  const lower = raw.trim().toLowerCase();
  if (["active", "confirmed", "paid", "completed", "approved", "verified", "done", "ok", "true"].includes(lower)) {
    return "ok";
  }
  if (["pending", "in_progress", "inprogress", "review", "warning", "draft", "processing"].includes(lower)) {
    return "warn";
  }
  if (["failed", "rejected", "banned", "cancelled", "suspended", "error", "overdue"].includes(lower)) {
    return "danger";
  }
  return undefined;
}

function inferTypeTag(col: ColumnSchema): string {
  if (col.isPrimaryKey) return "PK";
  if (col.foreignKey) return "FK";
  if (col.sensitivity === "masked") return "masqué";
  if (col.sensitivity === "presenceOnly") return "doc";
  const dt = col.dataType.toLowerCase();
  if (dt.includes("time") || dt.includes("date")) return "date";
  if (dt.includes("json")) return "json";
  if (dt.includes("bool")) return "bool";
  if (dt.includes("int") || dt.includes("num") || dt.includes("dec") || dt.includes("real") || dt.includes("float")) {
    return "num";
  }
  return "texte";
}

function formatObjectCell(raw: unknown): { text: string; tooltip: string } {
  const pretty = JSON.stringify(raw, null, 2) ?? String(raw);
  if (Array.isArray(raw)) {
    return { text: `[${raw.length} élém.]`, tooltip: pretty };
  }
  if (raw && typeof raw === "object") {
    const keys = Object.keys(raw);
    return { text: `{${keys.length} clé${keys.length > 1 ? "s" : ""}}`, tooltip: pretty };
  }
  return { text: String(raw), tooltip: String(raw) };
}

/**
 * Formate proprement une cellule SQL brute selon son type, sa sensibilité et sa lisibilité.
 */
export function formatExplorerCell(col: ColumnSchema, raw: unknown): FormattedCellInfo {
  if (raw === null || raw === undefined) {
    return { text: "NULL", tooltip: "Valeur nulle", isNull: true, isJson: false, copyValue: null };
  }
  if (col.sensitivity === "presenceOnly") {
    const text = String(raw);
    return {
      text,
      tooltip: text,
      isNull: false,
      isJson: false,
      badgeTone: text === "présent" ? "ok" : "neutral",
      copyValue: null,
    };
  }
  if (col.sensitivity === "masked") {
    const text = String(raw);
    return { text, tooltip: "Donnée masquée (révélation auditée)", isNull: false, isJson: false, copyValue: null };
  }
  if (typeof raw === "boolean") {
    return {
      text: raw ? "Oui" : "Non",
      tooltip: String(raw),
      isNull: false,
      isJson: false,
      badgeTone: raw ? "ok" : "neutral",
      copyValue: String(raw),
    };
  }
  if (typeof raw === "object") {
    const obj = formatObjectCell(raw);
    return { text: obj.text, tooltip: obj.tooltip, isNull: false, isJson: true, copyValue: obj.tooltip };
  }
  const str = String(raw);
  const dt = col.dataType.toLowerCase();
  if ((dt.includes("time") || dt.includes("date")) && str.length >= 10 && !Number.isNaN(Date.parse(str))) {
    return { text: formatAbidjanDate(str, "datetime"), tooltip: str, isNull: false, isJson: false, copyValue: str };
  }
  if ((dt.includes("int") || dt.includes("num") || dt.includes("dec") || dt.includes("float")) && str !== "") {
    const num = Number(str);
    if (Number.isFinite(num) && !col.isPrimaryKey) {
      const formatted = Number.isInteger(num) ? INT_FORMATTER.format(num) : DEC_FORMATTER.format(num);
      return { text: formatted, tooltip: str, isNull: false, isJson: false, copyValue: str };
    }
  }
  const lowerName = col.name.toLowerCase();
  const statusTone =
    lowerName.includes("status") || lowerName.includes("state") || lowerName === "role"
      ? inferStatusTone(str)
      : undefined;
  return {
    text: str,
    tooltip: str,
    isNull: false,
    isJson: false,
    badgeTone: statusTone,
    copyValue: str,
  };
}

/**
 * Construit les colonnes typées de DataTable pour toutes les colonnes d'une table SQL.
 */
export function buildExplorerTableColumns(
  columns: readonly ColumnSchema[],
): DataTableColumn<Record<string, unknown>>[] {
  return columns.map((col) => {
    const dt = col.dataType.toLowerCase();
    const isNumeric = dt.includes("int") || dt.includes("num") || dt.includes("dec") || dt.includes("float");
    const isDate = dt.includes("time") || dt.includes("date");
    return {
      key: col.name,
      label: col.name,
      dataType: isNumeric && !col.isPrimaryKey ? "number" : isDate ? "date" : "text",
      sortable: true,
      align: isNumeric && !col.isPrimaryKey ? "right" : "left",
      mono: col.isPrimaryKey || col.sensitivity === "masked" || dt.includes("uuid") || dt.includes("json"),
      typeTag: inferTypeTag(col),
      sortValue: (row) => {
        const val = row[col.name];
        if (val === null || val === undefined) return "";
        if (typeof val === "number") return val;
        return typeof val === "object" ? JSON.stringify(val) : String(val);
      },
      cellText: (row) => formatExplorerCell(col, row[col.name]).text,
      tooltip: (row) => formatExplorerCell(col, row[col.name]).tooltip,
      isNull: (row) => row[col.name] === null || row[col.name] === undefined,
      copyValue: (row) => formatExplorerCell(col, row[col.name]).copyValue,
      badgeTone: (row) => formatExplorerCell(col, row[col.name]).badgeTone,
    };
  });
}

/**
 * Prépare la valeur d'un champ pour l'affichage détaillé dans le tiroir ligne.
 */
export function formatDrawerFieldValue(
  col: ColumnSchema,
  raw: unknown,
): { text: string; isJson: boolean; isNull: boolean } {
  if (raw === null || raw === undefined) return { text: "NULL", isJson: false, isNull: true };
  if (typeof raw === "object") {
    return { text: JSON.stringify(raw, null, 2) ?? String(raw), isJson: true, isNull: false };
  }
  const formatted = formatExplorerCell(col, raw);
  return { text: formatted.text, isJson: formatted.isJson, isNull: formatted.isNull };
}

/**
 * Copie une valeur dans le presse-papiers et notifie l'utilisateur via toast.
 */
export async function copyExplorerValue(
  value: string,
  label: string,
  toasts: ToastController,
): Promise<void> {
  try {
    await navigator.clipboard.writeText(value);
    toasts.push({ tone: "ok", title: "Valeur copiée", description: label });
  } catch {
    toasts.push({ tone: "warn", title: "Copie impossible" });
  }
}
