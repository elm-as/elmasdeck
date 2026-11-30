import assert from "node:assert/strict";
import test from "node:test";
import { ALPHA_PROJECTS, BETA_PROJECTS, createBaseMockState } from "../fixtures/domain-telemetry-fixtures.mjs";
import { createFirstLaunchSettings } from "../fixtures/settings-and-workspaces.mjs";
import {
  executePaletteCommand,
  selectIdeAndSave,
  setModulesInSettings,
} from "../tauri-runtime/settings-ui-actions.mjs";
import { openMockedSpaSession } from "../tauri-runtime/spa-test-harness.mjs";
import {
  assertNoBrowserErrors,
  clearIpcCalls,
  clickButtonMatching,
  getActiveSectionInfo,
  getBodyText,
  getIpcCalls,
  getVisibleSidebarLabels,
  openSettingsDrawer,
  pressCtrlShortcut,
  waitForCondition,
} from "../tauri-runtime/spa-ui-driver.mjs";

const DIALOG_SCOPE = '[role="dialog"], [aria-modal="true"], .settings-drawer';

test("T4-01: First-Launch Commercial Onboarding to First IDE Launch", async () => {
  const studioRoot = "C:\\Code\\Studio";
  const state = createBaseMockState({
    settings: createFirstLaunchSettings(),
    pickFolderResult: studioRoot,
    holdScan: true,
    projectsByRoot: { [studioRoot]: ALPHA_PROJECTS },
  });
  const app = await openMockedSpaSession(state);
  try {
    const initialScans = await getIpcCalls(app.session, "scan_workspace_projects");
    assert.equal(initialScans.length, 0, "First launch must block workspace scan until onboarding completes.");

    await clickButtonMatching(app.session, "parcourir|choisir|s[ée]lectionner|dossier|browse", DIALOG_SCOPE);
    await selectIdeAndSave(app.session, "cursor");

    await waitForCondition(
      app.session,
      `Boolean(document.querySelector('[aria-busy="true"], .skeleton'))`,
      2000,
    );
    await app.session.evaluate("window.__ELMAS_E2E__.releaseScan()");
    await waitForCondition(app.session, `document.body.innerText.includes("elmas-web")`, 3500);

    await pressCtrlShortcut(app.session, "4");
    await clickButtonMatching(app.session, "^IDE$", "main");
    const ideCalls = await getIpcCalls(app.session, "open_project_in_ide");
    assert.equal(ideCalls.at(-1)?.args?.ide, "cursor");
    assert.equal(windowSavedCompleted(await getIpcCalls(app.session, "save_app_settings")), true);
    await assertNoBrowserErrors(app.session);
  } finally {
    await app.close();
  }
});

function windowSavedCompleted(saveCalls) {
  const latest = saveCalls.at(-1)?.args?.settings ?? saveCalls.at(-1)?.args;
  return Boolean(latest?.onboardingCompleted);
}

test("T4-02: Multi-Workspace Engineering Context Switch & Reload Persistence", async () => {
  const betaRoot = "D:\\Clients\\Beta";
  const state = createBaseMockState({
    pickFolderResult: betaRoot,
    projectsByRoot: {
      "D:\\Work\\StudioAlpha": ALPHA_PROJECTS,
      [betaRoot]: BETA_PROJECTS,
    },
  });
  const app = await openMockedSpaSession(state);
  try {
    await waitForCondition(app.session, `document.body.innerText.includes("elmas-web")`, 3000);
    await openSettingsDrawer(app.session);
    await clickButtonMatching(app.session, "ajouter.*workspace|nouveau workspace|\\+ workspace", DIALOG_SCOPE);
    await selectIdeAndSave(app.session, "code").catch(() => {});

    await executePaletteCommand(app.session, "Beta");
    await waitForCondition(app.session, `document.body.innerText.includes("beta-portal")`, 3500);

    await app.session.reload();
    await waitForCondition(app.session, `document.body.innerText.includes("beta-portal")`, 3500);
    const hasOnboarding = await app.session.evaluate(
      `Boolean(document.querySelector('#onboarding-title, [aria-labelledby="onboarding-title"], [data-onboarding], .onboarding-modal'))`,
    );
    assert.equal(hasOnboarding, false, "Reload after reload persistence must not re-trigger onboarding.");
    await assertNoBrowserErrors(app.session);
  } finally {
    await app.close();
  }
});

test("T4-03: Minimalist Studio Mode disables all 4 optional modules & restores on demand", async () => {
  const app = await openMockedSpaSession(createBaseMockState());
  try {
    await setModulesInSettings(app.session, ["netlify", "cloud", "spotify", "discord"]);
    const labels = await getVisibleSidebarLabels(app.session);
    assert.equal(labels.length, 6, `Expected 6 core workspace items, got: ${labels.join(", ")}`);
    assert.doesNotMatch(labels.join(" | "), /spotify|discord/i);
    assert.equal(await app.session.evaluate(`Boolean(document.querySelector(".now-card, .bubble"))`), false);

    await pressCtrlShortcut(app.session, "4");
    assert.match((await getActiveSectionInfo(app.session)).activeNavText, /projets/i);

    await clearIpcCalls(app.session);
    await clickButtonMatching(app.session, "actualiser|sync|refresh", "header");
    await new Promise((resolve) => setTimeout(resolve, 250));
    const cmds = (await getIpcCalls(app.session)).map((c) => c.cmd);
    assert.equal(cmds.includes("fetch_netlify_overview"), false);
    assert.equal(cmds.includes("fetch_cloud_overview"), false);
    assert.equal(cmds.includes("fetch_now_playing"), false);

    await setModulesInSettings(app.session, ["spotify", "netlify"]);
    const restored = (await getVisibleSidebarLabels(app.session)).join(" | ");
    assert.match(restored, /spotify/i);
    await pressCtrlShortcut(app.session, "1");
    const body = await getBodyText(app.session);
    assert.match(body, /Sites en ligne/i);
    assert.match(body, /Aucune lecture|Midnight City/i);
  } finally {
    await app.close();
  }
});
