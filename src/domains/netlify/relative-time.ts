/**
 * Formats an ISO timestamp as a compact French relative duration ("il y a 3 h").
 * Returns "—" for empty or unparsable input; future dates are reported as "à l'instant".
 */
export function formatRelativeTime(iso: string, now: number = Date.now()): string {
  if (!iso) return "—";
  const timestamp = new Date(iso).getTime();
  if (Number.isNaN(timestamp)) return "—";

  const minutes = Math.round((now - timestamp) / 60000);
  if (minutes < 1) return "à l'instant";
  if (minutes < 60) return `il y a ${minutes} min`;

  const hours = Math.round(minutes / 60);
  if (hours < 24) return `il y a ${hours} h`;

  const days = Math.round(hours / 24);
  if (days < 30) return `il y a ${days} j`;

  const months = Math.round(days / 30);
  if (months < 12) return `il y a ${months} mois`;
  return `il y a ${Math.round(months / 12)} an(s)`;
}
