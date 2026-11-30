export type ColumnDataType = "text" | "number" | "date";
export type SortDirection = "ascending" | "descending";
export type TableDensity = "compact" | "normal" | "comfortable";

export interface TableFilterOption {
  value: string;
  label: string;
}

export interface TableSortState {
  key: string;
  direction: SortDirection;
}

export interface DataTableColumn<T> {
  key: string;
  label: string;
  dataType?: ColumnDataType;
  sortable?: boolean;
  align?: "left" | "right";
  mono?: boolean;
  width?: string;
  typeTag?: string;
  sortValue?: (row: T) => string | number;
  cellText: (row: T) => string;
  cellSubtext?: (row: T) => string;
  tooltip?: (row: T) => string;
  isNull?: (row: T) => boolean;
  copyValue?: (row: T) => string | null;
  badgeTone?: (row: T) => "neutral" | "accent" | "ok" | "warn" | "danger" | undefined;
}

export interface StoredTablePrefs {
  visibleKeys?: string[];
  density?: TableDensity;
}

const FRENCH_COLLATOR = new Intl.Collator("fr", {
  numeric: true,
  sensitivity: "base",
});

/**
 * Filtre les lignes d'un tableau selon une requête texte et une valeur de statut optionnelle.
 */
export function filterTableRows<T>(input: {
  rows: readonly T[];
  columns: readonly DataTableColumn<T>[];
  query: string;
  statusFilter?: string;
  getStatus?: (row: T) => string;
}): T[] {
  const normalizedQuery = input.query.trim().toLowerCase();
  const activeStatus = input.statusFilter ?? "all";

  return input.rows.filter((row) => {
    if (activeStatus !== "all" && input.getStatus && input.getStatus(row) !== activeStatus) {
      return false;
    }
    if (!normalizedQuery) return true;

    return input.columns.some((col) => {
      const main = col.cellText(row).toLowerCase();
      const sub = col.cellSubtext ? col.cellSubtext(row).toLowerCase() : "";
      return main.includes(normalizedQuery) || sub.includes(normalizedQuery);
    });
  });
}

function toTimestampOrNumber(raw: string | number, dataType: ColumnDataType): number {
  if (typeof raw === "number") return Number.isFinite(raw) ? raw : 0;
  if (dataType === "date") {
    const ms = Date.parse(raw);
    return Number.isNaN(ms) ? 0 : ms;
  }
  const parsed = Number(raw);
  return Number.isFinite(parsed) ? parsed : 0;
}

/**
 * Trie les lignes d'un tableau sans muter le tableau source, en utilisant
 * `Intl.Collator("fr")` pour le texte et les valeurs brutes pour nombres/dates.
 */
export function sortTableRows<T>(
  rows: readonly T[],
  columns: readonly DataTableColumn<T>[],
  sort: TableSortState | null,
): T[] {
  if (!sort) return [...rows];
  const column = columns.find((col) => col.key === sort.key);
  if (!column) return [...rows];

  const factor = sort.direction === "ascending" ? 1 : -1;
  const dataType = column.dataType ?? "text";
  const readRaw = (row: T) => (column.sortValue ? column.sortValue(row) : column.cellText(row));

  return [...rows].sort((a, b) => {
    const valA = readRaw(a);
    const valB = readRaw(b);
    if (dataType === "number" || dataType === "date") {
      return factor * (toTimestampOrNumber(valA, dataType) - toTimestampOrNumber(valB, dataType));
    }
    return factor * FRENCH_COLLATOR.compare(String(valA), String(valB));
  });
}

function escapeCsvCell(value: string): string {
  const needsQuotes = /[";,\r\n]/.test(value);
  const safe = value.replace(/"/g, '""');
  return needsQuotes ? `"${safe}"` : safe;
}

/**
 * Sérialise des lignes filtrées au format CSV UTF-8 avec BOM pour ouverture directe dans Excel.
 */
export function buildCsvContent<T>(
  rows: readonly T[],
  columns: readonly DataTableColumn<T>[],
): string {
  const header = columns.map((col) => escapeCsvCell(col.label)).join(";");
  const body = rows.map((row) =>
    columns.map((col) => escapeCsvCell(col.cellText(row))).join(";"),
  );
  return `\uFEFF${[header, ...body].join("\r\n")}`;
}

/**
 * Sérialise des lignes filtrées au format JSON structuré selon les colonnes visibles.
 */
export function buildJsonContent<T>(
  rows: readonly T[],
  columns: readonly DataTableColumn<T>[],
): string {
  const mapped = rows.map((row) => {
    const obj: Record<string, string | null> = {};
    for (const col of columns) {
      obj[col.key] = col.isNull?.(row) ? null : col.cellText(row);
    }
    return obj;
  });
  return JSON.stringify(mapped, null, 2);
}

/**
 * Déclenche le téléchargement local d'un fichier texte généré côté client.
 */
export function downloadTextFile(filename: string, content: string, mimeType: string): void {
  if (typeof document === "undefined") return;
  const blob = new Blob([content], { type: mimeType });
  const url = URL.createObjectURL(blob);
  const anchor = document.createElement("a");
  anchor.href = url;
  anchor.download = filename;
  document.body.appendChild(anchor);
  anchor.click();
  anchor.remove();
  URL.revokeObjectURL(url);
}

/**
 * Déclenche le téléchargement local d'un fichier CSV généré côté client.
 */
export function downloadCsvFile(filename: string, csvContent: string): void {
  downloadTextFile(filename, csvContent, "text/csv;charset=utf-8;");
}

/**
 * Charge les préférences locales de colonnes et densité d'un tableau sans lever d'erreur.
 */
export function loadTablePrefs(storageKey: string): StoredTablePrefs {
  if (!storageKey || typeof localStorage === "undefined") return {};
  try {
    const raw = localStorage.getItem(`elmasdeck.table.${storageKey}`);
    return raw ? (JSON.parse(raw) as StoredTablePrefs) : {};
  } catch {
    return {};
  }
}

/**
 * Enregistre les préférences de colonnes et densité d'un tableau dans `localStorage`.
 */
export function saveTablePrefs(storageKey: string, prefs: StoredTablePrefs): void {
  if (!storageKey || typeof localStorage === "undefined") return;
  try {
    localStorage.setItem(`elmasdeck.table.${storageKey}`, JSON.stringify(prefs));
  } catch {
    // Stockage privé ou quota saturé : dégradation silencieuse sans bloquer l'UI.
  }
}
