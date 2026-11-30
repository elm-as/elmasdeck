import assert from "node:assert/strict";
import test from "node:test";
import { createBaseMockState } from "../fixtures/domain-telemetry-fixtures.mjs";
import { createMultiWorkspaceSettings } from "../fixtures/settings-and-workspaces.mjs";
import {
  executePaletteCommand,
  setModulesInSettings,
  toggleThemeViaPalette,
} from "../tauri-runtime/settings-ui-actions.mjs";
import { openMockedSpaSession } from "../tauri-runtime/spa-test-harness.mjs";
import {
  assertNoBrowserErrors,
  clearIpcCalls,
  clickButtonMatching,
  getActiveSectionInfo,
  getIpcCalls,
  getVisibleSidebarLabels,
  openCommandPalette,
  openSettingsDrawer,
  pressCtrlShortcut,
  pressKey,
  setMockState,
  waitForCondition,
} from "../tauri-runtime/spa-ui-driver.mjs";

const DIALOG_SCOPE = '[role="dialog"], [aria-modal="true"], .settings-drawer';

test("T3-01: Light Theme x Ctrl+K x Module Gating keeps disabled modules hidden after theme flip", async () => {
  const app = await openMockedSpaSession(createBaseMockState());
  try {
    await setModulesInSettings(app.session, ["cloud", "discord"]);
    await toggleThemeViaPalette(app.session, "clair");
    assert.equal(await app.session.evaluate("document.documentElement.dataset.theme"), "light");

    const sidebarJoined = (await getVisibleSidebarLabels(app.session)).join(" | ");
    assert.doesNotMatch(sidebarJoined, /cloud|discord/i);

    await openCommandPalette(app.session);
    const paletteText = await app.session.evaluate(`document.querySelector(${JSON.stringify(DIALOG_SCOPE)})?.innerText || ""`);
    assert.doesNotMatch(paletteText, /cloud|discord/i);
  } finally {
    await app.close();
  }
});

test("T3-02: Disabled spotify stops SMTC/Spotify polling & hides card/bubble, then resumes when enabled", async () => {
  const base = createBaseMockState();
  base.settings.enabledModules.spotify = false;
  const app = await openMockedSpaSession(base);
  try {
    await clearIpcCalls(app.session);
    await new Promise((resolve) => setTimeout(resolve, 1400));

    const blockedCalls = (await getIpcCalls(app.session)).filter((c) =>
      c.cmd === "fetch_now_playing" || c.cmd === "spotify_status" || c.cmd === "spotify_playback",
    );
    assert.deepEqual(blockedCalls, [], "Disabled spotify must not poll fetch_now_playing or spotify_*.");
    assert.equal(await app.session.evaluate(`Boolean(document.querySelector(".now-card, .bubble"))`), false);

    await setModulesInSettings(app.session, ["spotify"]);
    await waitForCondition(
      app.session,
      `window.__ELMAS_E2E__.getIpcCalls().some((c) => c.cmd === "fetch_now_playing")`,
      3500,
    );
    assert.equal(await app.session.evaluate(`Boolean(document.querySelector(".now-card"))`), true);
  } finally {
    await app.close();
  }
});

test("T3-03: Disabled discord closes active FloatingWebAppWindow and restores button without auto-reopening", async () => {
  const app = await openMockedSpaSession(createBaseMockState());
  try {
    await clickButtonMatching(app.session, "discord", "aside");
    await clearIpcCalls(app.session);
    await setModulesInSettings(app.session, ["discord"]);

    const hideCalls = await getIpcCalls(app.session, "hide_all_embedded_views");
    assert.ok(hideCalls.length > 0, "Expected hide_all_embedded_views when disabling discord.");
    assert.doesNotMatch((await getVisibleSidebarLabels(app.session)).join(" | "), /discord/i);

    await clearIpcCalls(app.session);
    await setModulesInSettings(app.session, ["discord"]);
    assert.match((await getVisibleSidebarLabels(app.session)).join(" | "), /discord/i);
    const mountCalls = await getIpcCalls(app.session, "mount_embedded_view");
    assert.equal(mountCalls.length, 0, "Re-enabling discord should restore button without auto-mounting.");
  } finally {
    await app.close();
  }
});

test("T3-04: Active native webview (/admin) invokes hide_all_embedded_views before Ctrl+K and Settings overlays", async () => {
  const app = await openMockedSpaSession(createBaseMockState());
  try {
    await clickButtonMatching(app.session, "consoles", "aside");
    await clickButtonMatching(app.session, "elmas-web|ouvrir", "main");
    await clearIpcCalls(app.session);

    await openCommandPalette(app.session);
    assert.ok((await getIpcCalls(app.session, "hide_all_embedded_views")).length > 0, "Ctrl+K must hide embedded webviews.");
    await pressKey(app.session, "Escape");

    await clearIpcCalls(app.session);
    await openSettingsDrawer(app.session);
    assert.ok((await getIpcCalls(app.session, "hide_all_embedded_views")).length > 0, "Settings must hide embedded webviews.");
    await pressKey(app.session, "Escape");
    await assertNoBrowserErrors(app.session);
  } finally {
    await app.close();
  }
});

test("T3-05: Multi-workspace switch triggers OverviewSkeletons and Ctrl+3 switches to Consoles", async () => {
  const app = await openMockedSpaSession(createBaseMockState({ settings: createMultiWorkspaceSettings() }));
  try {
    await setMockState(app.session, { holdScan: true });
    await executePaletteCommand(app.session, "Client Beta");

    await waitForCondition(
      app.session,
      `Boolean(document.querySelector('[aria-busy="true"], .skeleton, [data-skeleton]'))`,
      2000,
    );
    await app.session.evaluate("window.__ELMAS_E2E__.releaseScan()");

    await waitForCondition(app.session, `document.body.innerText.includes("beta-portal")`, 3500);
    await pressCtrlShortcut(app.session, "3");
    assert.match((await getActiveSectionInfo(app.session)).activeNavText, /consoles/i);
  } finally {
    await app.close();
  }
});
