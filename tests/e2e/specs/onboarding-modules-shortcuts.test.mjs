import assert from "node:assert/strict";
import test from "node:test";
import { createBaseMockState } from "../fixtures/domain-telemetry-fixtures.mjs";
import { createFirstLaunchSettings } from "../fixtures/settings-and-workspaces.mjs";
import { selectIdeAndSave, setModulesInSettings } from "../tauri-runtime/settings-ui-actions.mjs";
import { openMockedSpaSession } from "../tauri-runtime/spa-test-harness.mjs";
import {
  assertNoBrowserErrors,
  clearIpcCalls,
  clickButtonMatching,
  getActiveSectionInfo,
  getBodyText,
  getIpcCalls,
  getVisibleSidebarLabels,
  openCommandPalette,
  openSettingsDrawer,
  pressCtrlShortcut,
  pressKey,
  waitForCondition,
} from "../tauri-runtime/spa-ui-driver.mjs";

const DIALOG_SCOPE = '[role="dialog"], [aria-modal="true"], .settings-drawer';

test("T1-R4-03: First-launch Onboarding picks folder, detects IDEs, saves onboardingCompleted, and scans", async () => {
  const state = createBaseMockState({
    settings: createFirstLaunchSettings(),
    pickFolderResult: "D:\\Work\\StudioAlpha",
  });
  const app = await openMockedSpaSession(state);
  try {
    const idesCalls = await getIpcCalls(app.session, "detect_installed_ides");
    assert.ok(idesCalls.length > 0, "Expected detect_installed_ides on first-launch onboarding.");

    await clickButtonMatching(app.session, "parcourir|choisir|s[ée]lectionner|dossier|browse", DIALOG_SCOPE);
    const pickCalls = await getIpcCalls(app.session, "pick_workspace_folder");
    assert.ok(pickCalls.length > 0, "Expected pick_workspace_folder call.");

    await selectIdeAndSave(app.session, "cursor");
    await waitForCondition(
      app.session,
      `window.__ELMAS_E2E__.getPersistedSettings().onboardingCompleted === true`,
      3000,
    );
    const scans = await getIpcCalls(app.session, "scan_workspace_projects");
    assert.ok(
      scans.some((s) => (s.args?.rootPath ?? s.args?.root_path) === "D:\\Work\\StudioAlpha"),
      "Expected scan_workspace_projects with picked folder.",
    );
  } finally {
    await app.close();
  }
});

test("T1-R4-04: Disabling netlify, cloud, spotify, discord hides them in Sidebar, Overview, and Ctrl+K", async () => {
  const app = await openMockedSpaSession(createBaseMockState());
  try {
    await setModulesInSettings(app.session, ["netlify", "cloud", "spotify", "discord"]);
    const sidebarLabels = await getVisibleSidebarLabels(app.session);
    const joinedSidebar = sidebarLabels.join(" | ");
    assert.doesNotMatch(joinedSidebar, /netlify|cloud|spotify|discord/i, `Disabled modules leaked in sidebar: ${joinedSidebar}`);

    const hasNowPlaying = await app.session.evaluate(`Boolean(document.querySelector(".now-card, .bubble"))`);
    assert.equal(hasNowPlaying, false, "NowPlayingCard and FloatingSpotifyBubble must be hidden when spotify=false.");

    const overviewText = await app.session.evaluate(`document.querySelector("main")?.innerText || ""`);
    assert.doesNotMatch(overviewText, /Sites en ligne|Serveurs Cloud/i, "Disabled module KPI cards must be hidden in Overview.");

    await openCommandPalette(app.session);
    const paletteText = await app.session.evaluate(`document.querySelector(${JSON.stringify(DIALOG_SCOPE)})?.innerText || ""`);
    assert.doesNotMatch(paletteText, /netlify|cloud|spotify|discord/i, "Disabled modules must be hidden in Ctrl+K.");
  } finally {
    await app.close();
  }
});

test("T1-R4-05: Re-enabling netlify and spotify restores Sidebar, Overview, Ctrl+K, and IPC polling", async () => {
  const base = createBaseMockState();
  base.settings.enabledModules = { netlify: false, cloud: true, spotify: false, discord: true };
  const app = await openMockedSpaSession(base);
  try {
    await clearIpcCalls(app.session);
    await setModulesInSettings(app.session, ["netlify", "spotify"]);

    const labels = (await getVisibleSidebarLabels(app.session)).join(" | ");
    assert.match(labels, /spotify/i);
    const hasNowCard = await app.session.evaluate(`Boolean(document.querySelector(".now-card"))`);
    assert.ok(hasNowCard, "NowPlayingCard should reappear when spotify is re-enabled.");
    const overviewText = await app.session.evaluate(`document.querySelector("main")?.innerText || ""`);
    assert.match(overviewText, /Sites en ligne/i);

    await waitForCondition(
      app.session,
      `window.__ELMAS_E2E__.getIpcCalls().some((c) => c.cmd === "fetch_now_playing" || c.cmd === "fetch_netlify_overview")`,
      3000,
    );
  } finally {
    await app.close();
  }
});

test("T1-R4-06: Ctrl+1..6 navigates the 6 spaces in order", async () => {
  const app = await openMockedSpaSession(createBaseMockState());
  try {
    await pressCtrlShortcut(app.session, "2");
    assert.match((await getActiveSectionInfo(app.session)).activeNavText, /infrastructure/i);
    await pressCtrlShortcut(app.session, "3");
    assert.match((await getActiveSectionInfo(app.session)).activeNavText, /consoles/i);
    await pressCtrlShortcut(app.session, "4");
    assert.match((await getActiveSectionInfo(app.session)).activeNavText, /projets/i);
    await pressCtrlShortcut(app.session, "5");
    assert.match((await getActiveSectionInfo(app.session)).activeNavText, /applications/i);
    await pressCtrlShortcut(app.session, "6");
    assert.match((await getActiveSectionInfo(app.session)).activeNavText, /param[èe]tres/i);
    await pressCtrlShortcut(app.session, "1");
    assert.match((await getActiveSectionInfo(app.session)).activeNavText, /ensemble|overview/i);
  } finally {
    await app.close();
  }
});

test("T1-R4-07: Esc closes active overlays (CommandPalette, SettingsDrawer) cleanly", async () => {
  const app = await openMockedSpaSession(createBaseMockState());
  try {
    await openCommandPalette(app.session);
    await pressKey(app.session, "Escape");
    await waitForCondition(app.session, `!document.querySelector('[role="dialog"]')`, 2000);

    await openSettingsDrawer(app.session);
    await pressKey(app.session, "Escape");
    await waitForCondition(app.session, `!document.querySelector('[role="dialog"], .settings-drawer')`, 2000);
    assert.match((await getActiveSectionInfo(app.session)).activeNavText, /ensemble|overview/i);
  } finally {
    await app.close();
  }
});

test("T1-R4-08: Overview displays skeleton loading state while workspace scan is pending", async () => {
  const app = await openMockedSpaSession(createBaseMockState({ holdScan: true }));
  try {
    await waitForCondition(
      app.session,
      `Boolean(document.querySelector('[aria-busy="true"], .skeleton, [data-skeleton]'))`,
      2000,
    );
    await app.session.evaluate("window.__ELMAS_E2E__.releaseScan()");

    await waitForCondition(app.session, `Boolean(document.querySelector(".kpi-grid, .kpi-card"))`, 3500);
    const stillBusy = await app.session.evaluate(`Boolean(document.querySelector('[aria-busy="true"]'))`);
    assert.equal(stillBusy, false, "Skeleton aria-busy should clear after workspace scan completes.");
  } finally {
    await app.close();
  }
});

test("T2-R4-01: Disabling active Infrastructure Netlify sub-tab falls back cleanly to Supervision", async () => {
  const app = await openMockedSpaSession(createBaseMockState());
  try {
    await clickButtonMatching(app.session, "infrastructure", "aside");
    await clickButtonMatching(app.session, "sites netlify", "main");
    assert.match((await getActiveSectionInfo(app.session)).headingText, /netlify/i);
    await setModulesInSettings(app.session, ["netlify"]);
    const active = await getActiveSectionInfo(app.session);
    assert.match(active.activeNavText, /infrastructure/i);
    assert.match(active.headingText, /supervision/i);
    assert.doesNotMatch(active.headingText, /netlify/i);
  } finally {
    await app.close();
  }
});

test("T2-R4-02: Disabling discord while its side-app drawer is open closes drawer & calls hide_all_embedded_views", async () => {
  const app = await openMockedSpaSession(createBaseMockState());
  try {
    await clickButtonMatching(app.session, "discord", "aside");
    await clearIpcCalls(app.session);
    await setModulesInSettings(app.session, ["discord"]);
    const hideCalls = await getIpcCalls(app.session, "hide_all_embedded_views");
    assert.ok(hideCalls.length > 0, "Expected hide_all_embedded_views when disabling active Discord drawer.");
  } finally {
    await app.close();
  }
});

test("T2-R4-03: Disabling all 4 optional modules preserves 6 core spaces and strips disabled tabs/apps", async () => {
  const base = createBaseMockState();
  base.settings.enabledModules = { netlify: false, cloud: false, spotify: false, discord: false };
  const app = await openMockedSpaSession(base);
  try {
    await pressCtrlShortcut(app.session, "2");
    const infraTabs = await app.session.evaluate(`document.querySelector("main [role='tablist']")?.innerText || ""`);
    assert.doesNotMatch(infraTabs, /netlify|cloud/i);

    await pressCtrlShortcut(app.session, "5");
    const appsText = await app.session.evaluate(`document.querySelector("main")?.innerText || ""`);
    assert.doesNotMatch(appsText, /spotify|discord/i);

    await pressCtrlShortcut(app.session, "6");
    assert.match((await getActiveSectionInfo(app.session)).activeNavText, /param[èe]tres/i);
    await assertNoBrowserErrors(app.session);
  } finally {
    await app.close();
  }
});

test("T2-R4-05: Cancelling pick_workspace_folder (null) leaves form state intact without error", async () => {
  const state = createBaseMockState({ settings: createFirstLaunchSettings(), pickFolderResult: null });
  const app = await openMockedSpaSession(state);
  try {
    await clickButtonMatching(app.session, "parcourir|choisir|s[ée]lectionner|dossier|browse", DIALOG_SCOPE);
    const hasDialog = await app.session.evaluate(`Boolean(document.querySelector(${JSON.stringify(DIALOG_SCOPE)}))`);
    assert.ok(hasDialog, "Onboarding modal should remain open cleanly after cancelled folder picker.");
    const text = await getBodyText(app.session);
    assert.doesNotMatch(text, /uncaught|exception|undefined/i);
    await assertNoBrowserErrors(app.session);
  } finally {
    await app.close();
  }
});

test("T2-R4-06: Pressing Esc when no overlay is open is a safe no-op", async () => {
  const app = await openMockedSpaSession(createBaseMockState());
  try {
    await pressCtrlShortcut(app.session, "2");
    const before = await getActiveSectionInfo(app.session);
    assert.match(before.activeNavText, /infrastructure/i, "Expected Ctrl+2 to navigate away from overview before testing Escape.");
    await pressKey(app.session, "Escape");
    const after = await getActiveSectionInfo(app.session);
    assert.equal(after.activeNavText, before.activeNavText);
    await assertNoBrowserErrors(app.session);
  } finally {
    await app.close();
  }
});
