# ElmasDeck

> **Édition Anniversaire Elmas · Avalonia Dev Community (ADC)** — *From Data to Systems*

**ElmasDeck** est un poste de commandement desktop personnel (*offline-first*, zéro donnée simulée) qui réunit en une seule interface native Windows/Desktop :
- un **Command Center multi-bases** (PostgreSQL, MySQL, SQLite, découverte `.env`, explorateur de tables & audit),
- **Tâches & Cycles** inspiré de **Plane** (Kanban Pointer-Events, Liste, Cycles, échéances),
- **Docs & Wiki** par blocs inspiré d'**AppFlowy** (`/slash`, modèles, arborescence, export Markdown),
- **Agenda & Créneaux** inspiré de **Cal.diy** (calendrier mensuel, types de créneaux, disponibilités, liaison avec les tâches),
- un **Cockpit Deep Work Focus** avec anneau SVG, stats/streak SQLite et **Capture rapide universelle** (`Ctrl+Shift+N`),
- un **Workspace Dev complet** (Supervision Netlify/Cloud, Consoles WebView2 natives, Projets locaux, Git auto-rebase, Runner, Applications & mini-lecteur Spotify temps réel).

![Ouverture ADC Anniversaire Elmas & Mur de Signatures](docs/screenshots/01-adc-intro-splash.png)

---

## Aperçu visuel

### Command Center & Cockpit Deep Work Focus

| Command Center (Obsidian Dark) | Cockpit Deep Work Focus + Spotify Deck |
| :---: | :---: |
| ![Command Center](docs/screenshots/02-command-center-dark.png) | ![Cockpit Deep Work Focus](docs/screenshots/03-focus-cockpit-dark.png) |

### Tâches (Plane), Docs (AppFlowy) & Agenda (Cal.diy)

| Kanban Tâches (Pointer-Events DnD) | Thème Clair + Pilule Focus & Mini Spotify |
| :---: | :---: |
| ![Tâches Kanban](docs/screenshots/04-tasks-kanban-dark.png) | ![Tâches Clair et Spotify](docs/screenshots/05-tasks-light-focus-spotify.png) |

| Docs & Wiki par blocs (AppFlowy) | Agenda & Créneaux (Cal.diy) |
| :---: | :---: |
| ![Docs & Wiki](docs/screenshots/06-docs-appflowy-dark.png) | ![Agenda & Créneaux](docs/screenshots/07-calendar-caldiy-dark.png) |

### Capture rapide, Passerelles & Explorateur Data

| Capture rapide (`Ctrl+Shift+N`) | Passerelles Tâche ↔ Focus / Doc / Agenda |
| :---: | :---: |
| ![Capture rapide](docs/screenshots/08-quick-capture-dark.png) | ![Passerelles Drawer](docs/screenshots/09-issue-drawer-bridges-dark.png) |

<p align="center">
  <img src="docs/screenshots/10-datatable-light.png" alt="Explorateur DataTable & Colonnes (thème clair)" width="88%" />
</p>

---

## Stack & Décisions structurantes

- **Tauri v2 (Rust) + Svelte 5 Runes (TypeScript) + ECharts**
  - **Pourquoi cette stack** : application desktop légère (~15–25 Mo au repos contre >200 Mo sous Electron), persistance locale atomique SQLite (`workspace.sqlite` via `sqlx`), Child WebViews natives (`window.add_child`) pour embarquer des consoles sans blocage `X-Frame-Options`, capture audio système WASAPI Windows et exécution Git/processus directe côté Rust.
- **Identité visuelle AppFlowy × Cal.com Monochrome**
  - Mode sombre **Obsidian Dark** (`#0A0A0A` canvas, `#141416` surface, `#1B1B1E` élevée, CTA `#FAFAFA`) et mode clair **Paper Light** (`#FFFFFF` / `#F7F7F8` / CTA `#111111`), statuts sémantiques stricts (`#22C55E`, `#F59E0B`, `#EF4444`) et accent analytique `#10B981`.
  - Typographie locale bundlée (`Plus Jakarta Sans`, `Inter`, `JetBrains Mono` en `tabular-nums`) et icônes vectorielles centralisées (`AppIcon.svelte`).
- **Organisation stricte (`ELMAS.md`)** : découpage par domaines métier (`src/domains/` et `src-tauri/src/`), contrats Rust → TypeScript générés automatiquement via `ts-rs`, fichiers limités à 350 lignes max et zéro mock opérationnel.

---

## Fonctionnalités principales

- **Écran d'ouverture ADC (`AdcIntroSplash`)** : séquence d'entrée célébrant l'anniversaire d'Elmas et le mur de signatures de l'*Avalonia Dev Community* (avec inspecteur zoom/pan + téléchargement), rejouable à tout moment via `Ctrl+K`.
- **Tâches & Cycles (`issues`)** : vues Kanban (`Backlog`, `À faire`, `En cours`, `En revue`, `Terminé`), Liste et Cycles ; glisser-déposer fluide par *Pointer Events* (compatible Windows WebView2 avec `dragDropEnabled: false`) et raccourcis `Alt+←` / `Alt+→`.
- **Docs & Wiki (`docs`)** : arborescence hiérarchique, pages épinglées, éditeur par blocs (`/` slash menu), modèles prêts à l'emploi, glisser-déposer des blocs, export Markdown en 1 clic et conversion d'une case *todo* en tâche Plane.
- **Agenda & Créneaux (`calendar`)** : grille mensuelle liée aux échéances des tâches, types de créneaux réutilisables, disponibilités hebdomadaires et tiroir de planification.
- **Cockpit Deep Work Focus (`focus`)** : minuterie `15m / 25m / 50m / 5m`, liaison avec les tâches Plane, notes de session, statistiques et *streak* journalier persistés dans `workspace.sqlite`, lecteur Spotify intégré et pilule live dans la barre supérieure.
- **Capture rapide & Passerelles (`Ctrl+Shift+N`)** : création immédiate d'une tâche, page Doc ou rendez-vous depuis n'importe quel écran ; création de *Spec Doc*, blocage d'agenda ou lancement de session Focus directement depuis une issue.
- **Explorateur BD & Command Center (`data-source`, `dashboard`)** : connexion multi-bases SQLite/PostgreSQL/MySQL, masquage PII/secrets par défaut, `DataTable` avec densité `S/M/L`, colonnes épinglées, sélecteur de colonnes persisté et export `CSV` / `JSON`.
- **Dev, Infrastructure & Git (`git_ops`, `runner`, `netlify`, `cloud`)** : inventaire de dépôts, `RunnerConsole` temps réel, consoles WebView2 et panneau `GitPanel` avec protection anti-fuite de secrets, bouton **Pull (rebase)** et **rattrapage automatique `pull --rebase --autostash`** si un push échoue pour divergence `non-fast-forward`.

---

## Raccourcis clavier

| Raccourci | Action |
| :--- | :--- |
| `Ctrl+K` | Ouvrir la Command Palette unifiée (pages, tâches, docs, RDV, projets, actions) |
| `Ctrl+Shift+F` | Ouvrir ou réduire le Cockpit Deep Work Focus |
| `Ctrl+Shift+N` | Ouvrir la Capture rapide universelle (Tâche / Note Doc / RDV) |
| `Ctrl+1` … `Ctrl+9` | Naviguer directement entre les espaces principaux |
| `Ctrl+B` | Replier ou déplier la barre latérale |
| `Ctrl+R` | Synchroniser l'ensemble du workspace et des modules |
| `Ctrl+,` | Ouvrir les Paramètres |
| `Alt+←` / `Alt+→` | Déplacer la carte Kanban sélectionnée vers la colonne précédente / suivante |
| `Échap` | Fermer le tiroir, la modale ou la vue superposée active |

---

## Prérequis & Lancement

- **Prérequis** : Node.js 22+, `pnpm`, chaîne Rust (`cargo` / `rustc`), Git et optionnellement GitHub CLI (`gh`) / Netlify CLI.

```powershell
# Installer les dépendances
pnpm install

# Lancer l'application desktop en développement
pnpm tauri dev

# Compiler l'installeur / binaire Windows
pnpm tauri build
```

### Vérifications qualité

```powershell
pnpm exec svelte-kit sync
pnpm exec svelte-check --tsconfig ./tsconfig.json
pnpm exec vite build
cargo test --manifest-path src-tauri/Cargo.toml
```

---

## Persistance locale & Données sensibles

- **Workspace SQLite (Tâches, Cycles, Docs, Agenda, Focus)** : `%APPDATA%\ElmasDeck\workspace.sqlite`
- **Paramètres & Workspaces** : `%APPDATA%\ElmasDeck\settings.json`
- **Profils de connexions BD (sans secrets)** : `%APPDATA%\ElmasDeck\connections.toml`
- **Clés API Cloud & OAuth Spotify PKCE** : `%APPDATA%\ElmasDeck\secrets.json` et `%APPDATA%\ElmasDeck\spotify.json` (Redirect URI : `http://127.0.0.1:47821/callback`)
- **Sessions WebView2 isolées** : `%LOCALAPPDATA%\com.elmas.elmasdeck\embedded-sessions`
- **Préférences d'affichage locales** : `localStorage` (`elmasdeck.preferences.v1`, `elmasdeck.consoles.v1`, `elmasdeck.spotify-float.v1`, `elmasdeck.datatable.*.v1`)
