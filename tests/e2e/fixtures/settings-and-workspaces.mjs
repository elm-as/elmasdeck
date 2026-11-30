export const DEFAULT_ENABLED_MODULES = {
  netlify: true,
  cloud: true,
  spotify: true,
  discord: true,
};

export const WORKSPACE_ALPHA = {
  id: "ws-alpha",
  name: "Studio Alpha",
  rootPath: "D:\\Work\\StudioAlpha",
  defaultIde: "agy",
};

export const WORKSPACE_BETA = {
  id: "ws-beta",
  name: "Client Beta",
  rootPath: "D:\\Clients\\Beta",
  defaultIde: "code",
};

export const INSTALLED_IDES_FULL = [
  { id: "agy", label: "Antigravity", path: "C:\\Users\\dev\\AppData\\Local\\Programs\\Antigravity\\Antigravity.exe", available: true },
  { id: "code", label: "VS Code", path: "C:\\Users\\dev\\AppData\\Local\\Programs\\Microsoft VS Code\\Code.exe", available: true },
  { id: "cursor", label: "Cursor", path: "C:\\Users\\dev\\AppData\\Local\\Programs\\cursor\\Cursor.exe", available: true },
];

export const INSTALLED_IDES_NONE = [
  { id: "agy", label: "Antigravity", path: "", available: false },
  { id: "code", label: "VS Code", path: "", available: false },
  { id: "cursor", label: "Cursor", path: "", available: false },
];

export function createFirstLaunchSettings(overrides = {}) {
  return {
    workspaces: [],
    activeWorkspaceId: null,
    theme: "dark",
    enabledModules: { ...DEFAULT_ENABLED_MODULES },
    onboardingCompleted: false,
    ...overrides,
  };
}

export function createConfiguredSettings(overrides = {}) {
  return {
    workspaces: [{ ...WORKSPACE_ALPHA }],
    activeWorkspaceId: WORKSPACE_ALPHA.id,
    theme: "dark",
    enabledModules: { ...DEFAULT_ENABLED_MODULES },
    onboardingCompleted: true,
    ...overrides,
  };
}

export function createMultiWorkspaceSettings(overrides = {}) {
  return createConfiguredSettings({
    workspaces: [{ ...WORKSPACE_ALPHA }, { ...WORKSPACE_BETA }],
    activeWorkspaceId: WORKSPACE_ALPHA.id,
    ...overrides,
  });
}
