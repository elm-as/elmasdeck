import { PROVIDER_META } from "../cloud/cloud-service";
import type { CloudProviderId, ProviderConnection } from "../cloud/cloud-types";
import type { NowPlayingDisplay } from "../media/now-playing-display";
import type { NetlifyAccountStatus } from "../netlify/netlify-types";
import type { DetectedIde, EnabledModulesDto } from "../settings/settings-types";
import type { AppIconName } from "../shell/app-icons";

export type AppCategoryId = "all" | "favorites" | "media_comm" | "editors" | "cloud";

export interface CatalogAppEntry {
  id: string;
  name: string;
  category: Exclude<AppCategoryId, "all" | "favorites">;
  categoryLabel: string;
  icon: AppIconName;
  statusLabel: string;
  statusTone: "ok" | "warn" | "idle" | "info";
  subtitle: string;
  primaryLabel: string;
  secondaryLabel?: string;
  externalUrl?: string;
  canRunPrimary: boolean;
  isDefaultIde?: boolean;
  rawIdeId?: string;
}

export interface BuildAppsCatalogInput {
  enabledModules: EnabledModulesDto;
  detectedIdes: readonly DetectedIde[];
  activeIde: string;
  spotifyConnected: boolean;
  nowPlaying: NowPlayingDisplay;
  netlifyAccount: NetlifyAccountStatus | null;
  netlifySitesCount: number;
  cloudProviders: readonly ProviderConnection[];
}

const CLOUD_DASHBOARD_URLS: Record<CloudProviderId, string> = {
  render: "https://dashboard.render.com",
  railway: "https://railway.app/dashboard",
  supabase: "https://supabase.com/dashboard",
  vercel: "https://vercel.com/dashboard",
};

/**
 * Builds the real catalog of integrated apps, local code editors, and cloud platforms.
 */
export function buildApplicationsCatalog(input: BuildAppsCatalogInput): CatalogAppEntry[] {
  const entries: CatalogAppEntry[] = [];

  if (input.enabledModules.spotify) {
    const trackText = input.nowPlaying.active
      ? `${input.nowPlaying.title} · ${input.nowPlaying.artist}`
      : "Lecteur OAuth PKCE & contrôle SMTC Windows";
    entries.push({
      id: "app-spotify",
      name: "Spotify",
      category: "media_comm",
      categoryLabel: "Audio & Communication",
      icon: "spotify",
      statusLabel: input.spotifyConnected
        ? "Connecté OAuth"
        : input.nowPlaying.active
          ? "SMTC Actif"
          : "Prêt",
      statusTone: input.spotifyConnected || input.nowPlaying.active ? "ok" : "idle",
      subtitle: trackText,
      primaryLabel: "Ouvrir le lecteur",
      secondaryLabel: "Configurer OAuth",
      externalUrl: "https://open.spotify.com",
      canRunPrimary: true,
    });
  }

  if (input.enabledModules.discord) {
    entries.push({
      id: "app-discord",
      name: "Discord",
      category: "media_comm",
      categoryLabel: "Audio & Communication",
      icon: "discord",
      statusLabel: "Session WebView2",
      statusTone: "info",
      subtitle: "Session persistante intégrée en panneau ancré ou dans Consoles",
      primaryLabel: "Panneau Discord",
      secondaryLabel: "Ouvrir dans Consoles",
      externalUrl: "https://discord.com/app",
      canRunPrimary: true,
    });
  }

  for (const ide of input.detectedIdes) {
    const isDefault = ide.id === input.activeIde;
    entries.push({
      id: `app-ide-${ide.id}`,
      name: ide.label,
      category: "editors",
      categoryLabel: "Éditeurs & IDE",
      icon: "code",
      statusLabel: ide.available ? "Détecté" : "Non détecté",
      statusTone: ide.available ? "ok" : "idle",
      subtitle: ide.path || "Exécutable non trouvé dans le PATH local",
      primaryLabel: "Ouvrir le workspace",
      secondaryLabel: isDefault ? undefined : "Définir par défaut",
      canRunPrimary: ide.available,
      isDefaultIde: isDefault,
      rawIdeId: String(ide.id),
    });
  }

  if (input.enabledModules.netlify) {
    const auth = Boolean(input.netlifyAccount?.authenticated);
    entries.push({
      id: "app-netlify",
      name: "Netlify",
      category: "cloud",
      categoryLabel: "Plateformes Cloud",
      icon: "netlify",
      statusLabel: auth ? "Authentifié" : "Hors ligne",
      statusTone: auth ? "ok" : "warn",
      subtitle: auth
        ? `${input.netlifySitesCount} site(s) synchronisé(s) (${input.netlifyAccount?.userName ?? "CLI"})`
        : "Authentification via netlify login ou NETLIFY_AUTH_TOKEN",
      primaryLabel: "Console Netlify",
      secondaryLabel: "Voir les sites",
      externalUrl: "https://app.netlify.com",
      canRunPrimary: true,
    });
  }

  if (input.enabledModules.cloud) {
    const ids = Object.keys(PROVIDER_META) as CloudProviderId[];
    for (const id of ids) {
      const conn = input.cloudProviders.find((p) => p.provider === id);
      const configured = Boolean(conn?.configured);
      entries.push({
        id: `app-cloud-${id}`,
        name: PROVIDER_META[id].label,
        category: "cloud",
        categoryLabel: "Plateformes Cloud",
        icon: "cloud",
        statusLabel: configured ? (conn?.error ? "Erreur clé" : `${conn?.count ?? 0} service(s)`) : "Non configuré",
        statusTone: configured ? (conn?.error ? "warn" : "ok") : "idle",
        subtitle: conn?.error ?? `Supervision API et dashboard ${PROVIDER_META[id].label}`,
        primaryLabel: "Console intégrée",
        secondaryLabel: "Clé API",
        externalUrl: CLOUD_DASHBOARD_URLS[id],
        canRunPrimary: true,
      });
    }
  }

  return entries;
}
