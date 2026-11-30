# ElmasDeck

**Premium Developer Workspace** personnel conçu pour centraliser l'environnement de développement local, les sites Netlify en production, les serveurs cloud, les consoles d'administration WebView2, le suivi Git et les applications intégrées au sein d'une interface desktop native sobre et rigoureuse.

---

## Décisions structurantes & Stack

- **Tauri v2 (Rust) + Svelte 5 Runes (TypeScript)**
  - **Pourquoi cette stack** : empreinte mémoire native réduite (~15–25 Mo contre >200 Mo sous Electron), scan disque et Git parallélisés côté Rust, gestion fiable des arbres de processus Windows (`taskkill /T /F`), intégration de Child WebViews natives (`window.add_child`) sans restriction `X-Frame-Options` ni perte de session, et réactivité fine côté UI via les Runes Svelte 5.
- **Direction artistique — Developer Workspace Premium** :
  - Palette sombre calibrée (`#101216` canvas, `#161920` surface principale, `#20242E` surface élevée, `#2C313F` bordures franches `1px`, `#E7EBF3` texte principal, `#949CAB` texte secondaire, `#388BFD` accent Bleu Cobalt maîtrisé) avec déclinaison claire complète (`[data-theme="light"]`).
  - Typographie locale bundlée (`Plus Jakarta Sans` / `Inter` + `JetBrains Mono` en `tabular-nums` sur l'ensemble des métriques, ports, latences, PID et chemins) et jeu d'icônes vectorielles homogène (`AppIcon.svelte`).

---

## Architecture UX en 6 espaces

L'application est organisée par domaines métier (`src/domains/` et `src-tauri/src/`) autour d'un shell desktop rétractable (`Sidebar` `Ctrl+B`, `TopBar` contextuelle sans bordure Windows 11, `NotificationsPopover`, et `CommandPalette` `Ctrl+K`) et de six espaces principaux :

1. **Overview (`Ctrl+1`)** — Centre de contrôle asymétrique : bandeau d'état global, disponibilité des sites, services cloud, incidents actifs, projets récents, flux d'activité, barres de latence HTTP, ports TCP actifs, raccourcis vers les consoles, tâches Studio, répartition des stacks et état des intégrations (widgets personnalisables).
2. **Infrastructure (`Ctrl+2`)** — Supervision unifiée regroupant *Supervision*, *Sites Netlify* (recherche, filtres, tri, état HTTP, latence, inspecteur de déploiements), *Serveurs Cloud* (Render, Railway, Supabase, Vercel + gestion des clés API), *Santé HTTP & Ports actifs* (distinction explicite Opérationnel vs Erreur HTTP 4xx/5xx vs Indisponibilité réseau/DNS) et *Historique des incidents* horodaté.
3. **Consoles (`Ctrl+3`)** — Navigateur intégré multi-onglets reposant sur les Child WebViews Tauri (`EmbeddedWebStage`) : groupes d'onglets (*Admin*, *Cloud*, *Localhost*, *Web*), barre d'adresse, historique précédent/suivant, rechargement, redémarrage de session, favoris, recherche et ouverture externe sans altérer le rendu des sites tiers.
4. **Projets & Git (`Ctrl+4`)** — Inventaire centralisé en vue Liste ou Grille : favoris, statut Studio, technologies détectées, dépôt et branche Git, dernier commit, emplacement local, filtres, tri, fiches projet (`ProjectSheet`), panneau `GitPanel` (commit, push, création de branche ou de dépôt GitHub avec protection anti-fuite de secrets) et console d'exécution temps réel (`RunnerConsole`).
5. **Applications (`Ctrl+5`)** — Bibliothèque d'applications classée par catégories (*Audio & Social*, *Éditeurs & IDE*, *Plateformes Cloud*, *Favoris*) conservant Spotify (OAuth PKCE + Windows SMTC filtré + spectre audio temps réel), Discord intégré et lancement direct des IDE installés (`Antigravity`, `VS Code`, `Cursor`).
6. **Paramètres (`Ctrl+6` / `Ctrl+,`)** — Configuration structurée en 9 rubriques : *Général & Workspaces*, *Apparence* (thème, densité, réduction des animations), *Navigation & Widgets*, *Modules & Intégrations*, *Raccourcis clavier*, *Stockage & Sessions*, *Notifications*, *Préférences* et *Informations*.

---

## Raccourcis clavier

| Raccourci | Action |
| :--- | :--- |
| `Ctrl+K` | Ouvrir la Command Palette globale (pages, projets, sites, consoles, apps, actions, paramètres) |
| `Ctrl+1` … `Ctrl+6` | Naviguer directement vers Overview, Infrastructure, Consoles, Projets & Git, Applications, Paramètres |
| `Ctrl+B` | Réduire ou déployer la barre latérale |
| `Ctrl+R` | Relancer la synchronisation complète du workspace actif |
| `Ctrl+,` | Ouvrir l'espace Paramètres |
| `Échap` | Fermer le panneau latéral, la modale active ou quitter les Paramètres |

---

## Prérequis & Lancement

- **Prérequis** : Node.js 22+, `pnpm`, toolchain Rust (`cargo` / `rustc`), et optionnellement `netlify-cli` authentifié (`netlify login`) ou `NETLIFY_AUTH_TOKEN`.

```powershell
# Développement
pnpm install
pnpm tauri dev

# Build de production Windows
pnpm tauri build
```

## Vérifications qualité & Tests E2E

```powershell
pnpm check
pnpm build
cargo check --manifest-path src-tauri/Cargo.toml
node tests/e2e/run-e2e-suite.mjs --build
```

---

## Persistance locale & Sécurité

- **Paramètres & Workspaces** : `%APPDATA%\ElmasDeck\settings.json`
- **Métadonnées Studio (tâches, notes, statuts)** : `%APPDATA%\ElmasDeck\studio.json`
- **Clés API Cloud & OAuth Spotify PKCE** : `%APPDATA%\ElmasDeck\secrets.json` et `%APPDATA%\ElmasDeck\spotify.json` (Redirect URI Spotify : `http://127.0.0.1:47821/callback`)
- **Sessions WebView2 isolées** : `%LOCALAPPDATA%\com.elmas.elmasdeck\embedded-sessions`
- **Préférences UI, onglets Consoles & journal d'incidents** : `localStorage` local (`elmasdeck.preferences.v1`, `elmasdeck.consoles.v1`, `elmasdeck.incidents.v1`)
