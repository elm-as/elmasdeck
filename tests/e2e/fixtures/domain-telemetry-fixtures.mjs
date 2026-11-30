import {
  INSTALLED_IDES_FULL,
  WORKSPACE_ALPHA,
  WORKSPACE_BETA,
  createConfiguredSettings,
} from "./settings-and-workspaces.mjs";

export const ALPHA_PROJECTS = [
  {
    id: "proj-elmas-web",
    name: "elmas-web",
    path: "D:\\Work\\StudioAlpha\\elmas-web",
    relativePath: "elmas-web",
    stacks: ["SvelteKit", "TypeScript"],
    netlifySiteId: "site-elmas-web",
    hasNetlifyToml: true,
    hasAdminRoute: true,
    adminPath: "/admin",
    devCommand: "pnpm dev",
    scripts: ["dev", "build", "check"],
    git: {
      branch: "main",
      dirtyCount: 2,
      lastCommitMessage: "feat: studio dashboard layout",
      lastCommitRelative: "il y a 2h",
    },
  },
  {
    id: "proj-core-api",
    name: "core-api",
    path: "D:\\Work\\StudioAlpha\\core-api",
    relativePath: "core-api",
    stacks: ["Rust", "Axum"],
    netlifySiteId: null,
    hasNetlifyToml: false,
    hasAdminRoute: false,
    adminPath: null,
    devCommand: "cargo run",
    scripts: ["build", "test"],
    git: {
      branch: "develop",
      dirtyCount: 0,
      lastCommitMessage: "chore: update health probe",
      lastCommitRelative: "hier",
    },
  },
  {
    id: "proj-long-monorepo-service",
    name: "monorepo-analytics-worker",
    path: "D:\\Work\\StudioAlpha\\packages\\services\\analytics-ingestion-worker-v2-production",
    relativePath: "packages/services/analytics-ingestion-worker-v2-production/src/workers/telemetry",
    stacks: ["Node", "TypeScript", "PostgreSQL"],
    netlifySiteId: null,
    hasNetlifyToml: false,
    hasAdminRoute: false,
    adminPath: null,
    devCommand: "npm run dev",
    scripts: ["dev"],
    git: null,
  },
];

export const BETA_PROJECTS = [
  {
    id: "proj-beta-portal",
    name: "beta-portal",
    path: "D:\\Clients\\Beta\\beta-portal",
    relativePath: "beta-portal",
    stacks: ["Next.js", "TypeScript"],
    netlifySiteId: "site-beta-portal",
    hasNetlifyToml: true,
    hasAdminRoute: true,
    adminPath: "/admin",
    devCommand: "npm run dev",
    scripts: ["dev", "build"],
    git: {
      branch: "release/v1",
      dirtyCount: 1,
      lastCommitMessage: "fix: client portal header",
      lastCommitRelative: "il y a 10m",
    },
  },
];

export const NETLIFY_OVERVIEW_FIXTURE = {
  account: {
    authenticated: true,
    userName: "elmas-studio",
    email: "studio@elmas.dev",
    source: "cli",
  },
  sites: [
    {
      id: "site-elmas-web",
      name: "elmas-web",
      url: "https://elmas-web.netlify.app",
      sslUrl: "https://elmas-web.netlify.app",
      adminUrl: "https://app.netlify.com/sites/elmas-web",
      repoUrl: "https://github.com/elmas/elmas-web",
      repoBranch: "main",
      updatedAt: "2026-11-27T08:00:00Z",
      publishedDeploy: {
        id: "dep-1",
        state: "ready",
        branch: "main",
        title: "Production deploy",
        errorMessage: null,
        createdAt: "2026-11-27T07:55:00Z",
        deployUrl: "https://elmas-web.netlify.app",
      },
    },
  ],
};

export const CLOUD_OVERVIEW_FIXTURE = {
  providers: [
    { provider: "render", configured: true, count: 1, error: null },
    { provider: "railway", configured: false, count: 0, error: null },
  ],
  services: [
    {
      id: "srv-render-1",
      provider: "render",
      name: "elmas-api-prod",
      kind: "web_service",
      status: "live",
      ok: true,
      url: "https://api.elmas.dev",
      region: "frankfurt",
      dashboardUrl: "https://dashboard.render.com/web/srv-render-1",
      canRedeploy: true,
    },
  ],
};

export const HEALTH_CHECKS_FIXTURE = [
  { url: "https://elmas-web.netlify.app", ok: true, statusCode: 200, latencyMs: 142, error: null },
  { url: "https://offline-staging.netlify.app", ok: false, statusCode: null, latencyMs: null, error: "Connection refused" },
];

export const ACTIVE_PORTS_FIXTURE = [
  { port: 5173, pid: 14820, processName: "node.exe", address: "127.0.0.1" },
  { port: 8080, pid: 999999, processName: "cargo.exe", address: "0.0.0.0" },
];

export const ADMIN_PROBES_FIXTURE = [
  { adminUrl: "https://elmas-web.netlify.app/admin", reachable: true, statusCode: 200 },
];

export const STUDIO_DATA_FIXTURE = {
  projects: {
    "proj-elmas-web": {
      summary: "Vitrine studio & console admin",
      status: "active",
      dueDate: "2026-12-01",
      coverImage: null,
      accentColor: "#E59A3C",
      todos: [
        { id: "todo-1", title: "Finaliser audit perf", done: false, dueDate: "2026-11-30", priority: "high" },
      ],
      videos: [],
      photos: [],
    },
  },
};

export const EMPTY_NOW_PLAYING = {
  active: false,
  title: "",
  artist: "",
  album: "",
  status: "Stopped",
  source: "",
  thumbnail: null,
};

export const SPOTIFY_NOW_PLAYING = {
  active: true,
  title: "Midnight City",
  artist: "M83",
  album: "Hurry Up, We're Dreaming",
  status: "Playing",
  source: "Spotify.exe",
  thumbnail: null,
};

export const GIT_STATUS_FIXTURE = {
  isRepo: true,
  branch: "main",
  upstream: "origin/main",
  ahead: 1,
  behind: 0,
  remoteUrl: "https://github.com/elmas/elmas-web.git",
  changed: [{ path: "src/App.svelte", code: "M" }],
};

export function createBaseMockState(overrides = {}) {
  return {
    settings: createConfiguredSettings(),
    ides: INSTALLED_IDES_FULL,
    pickFolderResult: null,
    scanDelayMs: 0,
    invalidRoots: ["Z:\\NonExistent\\Path"],
    projects: ALPHA_PROJECTS,
    projectsByRoot: {
      [WORKSPACE_ALPHA.rootPath]: ALPHA_PROJECTS,
      [WORKSPACE_BETA.rootPath]: BETA_PROJECTS,
    },
    netlifyOverview: NETLIFY_OVERVIEW_FIXTURE,
    netlifyDeploys: [NETLIFY_OVERVIEW_FIXTURE.sites[0].publishedDeploy],
    cloudOverview: CLOUD_OVERVIEW_FIXTURE,
    healthChecks: HEALTH_CHECKS_FIXTURE,
    activePorts: ACTIVE_PORTS_FIXTURE,
    adminProbes: ADMIN_PROBES_FIXTURE,
    studioData: STUDIO_DATA_FIXTURE,
    nowPlaying: EMPTY_NOW_PLAYING,
    spotifyStatus: { clientIdSaved: false, connected: false, redirectUri: "http://127.0.0.1:8888/callback" },
    gitStatus: GIT_STATUS_FIXTURE,
    runningProjects: [],
    ...overrides,
  };
}
