const ABIDJAN_TZ = "Africa/Abidjan";

const NUMBER_FORMATTER = new Intl.NumberFormat("fr-FR", {
  maximumFractionDigits: 0,
});

const PERCENT_FORMATTER = new Intl.NumberFormat("fr-FR", {
  minimumFractionDigits: 1,
  maximumFractionDigits: 1,
});

const DATE_SHORT_FORMATTER = new Intl.DateTimeFormat("fr-FR", {
  timeZone: ABIDJAN_TZ,
  day: "2-digit",
  month: "short",
});

const DATE_MEDIUM_FORMATTER = new Intl.DateTimeFormat("fr-FR", {
  timeZone: ABIDJAN_TZ,
  day: "2-digit",
  month: "short",
  year: "numeric",
});

const DATETIME_FORMATTER = new Intl.DateTimeFormat("fr-FR", {
  timeZone: ABIDJAN_TZ,
  day: "2-digit",
  month: "short",
  year: "numeric",
  hour: "2-digit",
  minute: "2-digit",
});

const TIME_FORMATTER = new Intl.DateTimeFormat("fr-FR", {
  timeZone: ABIDJAN_TZ,
  hour: "2-digit",
  minute: "2-digit",
});

function normalizeFrenchSpaces(text: string): string {
  return text.replace(/[\u202f\u00a0]/g, " ");
}

/**
 * Formate un montant en francs CFA sans décimales (ex. `1 250 000 F`).
 * Retourne `"0 F"` si la valeur fournie n'est pas un nombre fini.
 */
export function formatFcfa(amount: number): string {
  if (!Number.isFinite(amount)) return "0 F";
  const rounded = Math.round(amount);
  return `${normalizeFrenchSpaces(NUMBER_FORMATTER.format(rounded))} F`;
}

/**
 * Formate un entier ou compteur avec séparateurs de milliers français.
 * Retourne `"0"` si la valeur n'est pas finie.
 */
export function formatNumber(value: number): string {
  if (!Number.isFinite(value)) return "0";
  return normalizeFrenchSpaces(NUMBER_FORMATTER.format(value));
}

/**
 * Formate une variation relative en pourcentage signé (ex. `+14,2 %`, `-3,1 %`).
 * Retourne `"0,0 %"` lorsque le delta est nul ou non fini.
 */
export function formatDeltaPercent(delta: number): string {
  if (!Number.isFinite(delta) || delta === 0) return "0,0 %";
  const sign = delta > 0 ? "+" : "-";
  const absFormatted = normalizeFrenchSpaces(PERCENT_FORMATTER.format(Math.abs(delta)));
  return `${sign}${absFormatted} %`;
}

/**
 * Formate une date ISO ou `Date` en français sur le fuseau `Africa/Abidjan` (UTC+0).
 * Retourne `"Date invalide"` si l'entrée ne peut pas être interprétée.
 */
export function formatAbidjanDate(
  input: Date | string,
  style: "short" | "medium" | "datetime" | "time" = "medium",
): string {
  const date = input instanceof Date ? input : new Date(input);
  if (Number.isNaN(date.getTime())) return "Date invalide";

  if (style === "short") return DATE_SHORT_FORMATTER.format(date);
  if (style === "datetime") return DATETIME_FORMATTER.format(date);
  if (style === "time") return TIME_FORMATTER.format(date);
  return DATE_MEDIUM_FORMATTER.format(date);
}

/**
 * Masque une donnée sensible (téléphone ivoirien ou adresse IP) pour l'affichage par défaut.
 * L'affichage en clair nécessite un geste explicite de révélation journalisé dans l'audit.
 */
export function maskSensitiveValue(value: string, kind: "phone" | "ip"): string {
  const trimmed = value.trim();
  if (!trimmed) return "Masqué";

  if (kind === "ip") {
    const parts = trimmed.split(".");
    if (parts.length === 4) {
      return `${parts[0]}.${parts[1]}.***.${parts[3]}`;
    }
    return `${trimmed.slice(0, 4)}***${trimmed.slice(-2)}`;
  }

  const digits = trimmed.replace(/\D/g, "");
  if (digits.length >= 10) {
    return `${digits.slice(0, 2)} ** ** ${digits.slice(-4, -2)} ${digits.slice(-2)}`;
  }
  if (digits.length >= 4) {
    return `${digits.slice(0, 2)} ** ${digits.slice(-2)}`;
  }
  return "** ** ** **";
}
