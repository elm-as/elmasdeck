export type ThemeMode = "dark" | "light";

const STORAGE_KEY = "elmascore-theme";

function readInitialTheme(): ThemeMode {
  if (typeof window === "undefined") return "dark";
  try {
    const stored = window.localStorage.getItem(STORAGE_KEY);
    if (stored === "light" || stored === "dark") return stored;
  } catch {
    return "dark";
  }
  return "dark";
}

function applyThemeToDocument(theme: ThemeMode): void {
  if (typeof document === "undefined") return;
  document.documentElement.dataset.theme = theme;
  const meta = document.querySelector<HTMLMetaElement>('meta[name="color-scheme"]');
  if (meta) {
    meta.content = theme;
  }
}

/**
 * Contrôleur réactif du thème clair/sombre synchronisé avec `<meta name="color-scheme">`
 * et persisté dans `localStorage` sans dépendance Tauri obligatoire.
 */
export class DesignThemeController {
  theme = $state<ThemeMode>("dark");

  constructor() {
    this.theme = readInitialTheme();
    applyThemeToDocument(this.theme);
  }

  setTheme(next: ThemeMode): void {
    this.theme = next;
    applyThemeToDocument(next);
    if (typeof window === "undefined") return;
    try {
      window.localStorage.setItem(STORAGE_KEY, next);
    } catch {
      // Stockage local indisponible (navigation restreinte) : le thème reste appliqué en mémoire.
    }
  }

  toggle(): void {
    this.setTheme(this.theme === "dark" ? "light" : "dark");
  }

  bindStorageSync(): () => void {
    if (typeof window === "undefined") return () => {};

    const handleStorage = (event: StorageEvent) => {
      if (event.key !== STORAGE_KEY) return;
      const next: ThemeMode = event.newValue === "light" ? "light" : "dark";
      this.theme = next;
      applyThemeToDocument(next);
    };

    window.addEventListener("storage", handleStorage);
    return () => window.removeEventListener("storage", handleStorage);
  }
}
