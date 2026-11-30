import assert from "node:assert/strict";
import test from "node:test";
import {
  SPOTIFY_NOW_PLAYING,
  createBaseMockState,
} from "../fixtures/domain-telemetry-fixtures.mjs";
import {
  createFirstLaunchSettings,
  createMultiWorkspaceSettings,
} from "../fixtures/settings-and-workspaces.mjs";
import {
  executePaletteCommand,
  selectIdeAndSave,
  setModulesInSettings,
  toggleThemeViaPalette,
} from "../tauri-runtime/settings-ui-actions.mjs";
import { openMockedSpaSession } from "../tauri-runtime/spa-test-harness.mjs";
import {
  assertNoBrowserErrors,
  clearIpcCalls,
  clickButtonMatching,
  getIpcCalls,
  pressCtrlShortcut,
  waitForCondition,
} from "../tauri-runtime/spa-ui-driver.mjs";

const DIALOG_SCOPE = '[role="dialog"], [aria-modal="true"], .settings-drawer';

test("T3-06: Onboarding x IDE Detection x Workspace Scan launches selected cursor IDE", async () => {
  const state = createBaseMockState({
    settings: createFirstLaunchSettings(),
    pickFolderResult: "D:\\Work\\StudioAlpha",
  });
  const app = await openMockedSpaSession(state);
  try {
    await clickButtonMatching(app.session, "parcourir|choisir|s[ée]lectionner|dossier|browse", DIALOG_SCOPE);
    await selectIdeAndSave(app.session, "cursor");
    await waitForCondition(app.session, `document.body.innerText.includes("elmas-web")`, 3500);

    await pressCtrlShortcut(app.session, "4");
    await clickButtonMatching(app.session, "^IDE$", "main");
    const ideCalls = await getIpcCalls(app.session, "open_project_in_ide");
    assert.ok(ideCalls.length > 0, "Expected open_project_in_ide invocation.");
    assert.equal(ideCalls.at(-1).args?.ide, "cursor");
  } finally {
    await app.close();
  }
});

test("T3-07: Disabling netlify + cloud skips their IPC refreshes and hides Overview KPI cards", async () => {
  const app = await openMockedSpaSession(createBaseMockState());
  try {
    await setModulesInSettings(app.session, ["netlify", "cloud"]);
    await clearIpcCalls(app.session);
    await clickButtonMatching(app.session, "actualiser|sync|refresh", "header");
    await new Promise((resolve) => setTimeout(resolve, 250));

    const calls = (await getIpcCalls(app.session)).map((c) => c.cmd);
    assert.equal(calls.includes("fetch_netlify_overview"), false, "Should skip fetch_netlify_overview when disabled.");
    assert.equal(calls.includes("fetch_cloud_overview"), false, "Should skip fetch_cloud_overview when disabled.");
    const overviewText = await app.session.evaluate(`document.querySelector("main")?.innerText || ""`);
    assert.doesNotMatch(overviewText, /Sites en ligne|Serveurs Cloud/i);
  } finally {
    await app.close();
  }
});

test("T3-08: Ctrl+K workspace switch clears open GitPanel so ws-1 state never leaks into ws-2", async () => {
  const app = await openMockedSpaSession(createBaseMockState({ settings: createMultiWorkspaceSettings() }));
  try {
    await pressCtrlShortcut(app.session, "4");
    await clickButtonMatching(app.session, "^Git$", "main");
    await waitForCondition(app.session, `document.body.innerText.includes("src/App.svelte")`, 2500);

    await executePaletteCommand(app.session, "Client Beta");
    await waitForCondition(app.session, `!document.body.innerText.includes("src/App.svelte")`, 2500);
    await assertNoBrowserErrors(app.session);
  } finally {
    await app.close();
  }
});

test("T3-09: RunnerConsole x Theme Flip x Win11 maximize keep JetBrains Mono tabular logs & controls", async () => {
  const app = await openMockedSpaSession(createBaseMockState());
  try {
    await pressCtrlShortcut(app.session, "4");
    await clickButtonMatching(app.session, "liste", "main");
    await clickButtonMatching(app.session, "lancer", "main");
    await waitForCondition(app.session, `window.__ELMAS_E2E__.getIpcCalls().some((c) => c.cmd === "start_project_runner")`, 2500);

    await app.session.evaluate(`window.__ELMAS_E2E__.emitTauriEvent("runner-log", {
      projectId: "proj-elmas-web", stream: "stdout", line: "ready in 142 ms on 5173", timestamp: "09:45:12"
    })`);
    await waitForCondition(
      app.session,
      `document.querySelector(".console-body")?.innerText.includes("ready in 142 ms on 5173")`,
      2500,
    );

    const logStyle = await app.session.evaluate(`(() => {
      const el = document.querySelector(".console-body");
      if (!el) return null;
      const cs = getComputedStyle(el);
      return { text: el.innerText, fontFamily: cs.fontFamily, fontVariantNumeric: cs.fontVariantNumeric };
    })()`);
    assert.ok(logStyle?.text.includes("09:45:12"), "Expected timestamp rendered in RunnerConsole.");
    assert.match(logStyle.fontVariantNumeric, /tabular-nums/);
    assert.match(logStyle.fontFamily, /JetBrains Mono/i);

    await toggleThemeViaPalette(app.session, "clair");
    assert.equal(await app.session.evaluate("document.documentElement.dataset.theme"), "light");
    await clickButtonMatching(app.session, "agrandir|maximize", "header");

    const winState = await app.session.evaluate("window.__ELMAS_E2E__.getWindowState()");
    assert.equal(winState.isMaximized, true);
    await assertNoBrowserErrors(app.session);
  } finally {
    await app.close();
  }
});

test("T3-10: SMTC Spotify playback x NowPlayingCard SVG icons x AudioSpectrum activation", async () => {
  const app = await openMockedSpaSession(createBaseMockState({
    nowPlaying: SPOTIFY_NOW_PLAYING,
    nextTrackTitle: "Resonance",
  }));
  try {
    await waitForCondition(app.session, `document.body.innerText.includes("Midnight City")`, 3500);
    const hasSvgControls = await app.session.evaluate(`(() => {
      const btns = Array.from(document.querySelectorAll(".now-card .ctrl"));
      return btns.length === 3 && btns.every((b) => Boolean(b.querySelector("svg")));
    })()`);
    assert.ok(hasSvgControls, "NowPlayingCard transport buttons must render <svg> icons.");

    const spectrumCalls = await getIpcCalls(app.session, "set_audio_spectrum_active");
    assert.ok(spectrumCalls.some((c) => c.args?.active === true), "Expected set_audio_spectrum_active(true).");

    await clickButtonMatching(app.session, "suivant|next", ".now-card");
    const mediaCalls = await getIpcCalls(app.session, "send_media_command");
    assert.ok(mediaCalls.some((c) => c.args?.action === "next"), "Expected send_media_command('next').");
  } finally {
    await app.close();
  }
});

test("T3-11: ProjectSheet task-first planner & interactive monthly calendar schedules and persists tasks", async () => {
  const app = await openMockedSpaSession(createBaseMockState());
  try {
    await pressCtrlShortcut(app.session, "4");
    await app.session.evaluate(`document.querySelector("table tbody tr.clickable")?.click()`);
    await waitForCondition(app.session, `Boolean(document.querySelector(".calendar-card .month-grid"))`, 2500);

    const gridInfo = await app.session.evaluate(`(() => {
      const cells = Array.from(document.querySelectorAll(".month-grid .day-cell"));
      const target = cells.find((c) => !c.classList.contains("outside"));
      target?.click();
      return { totalCells: cells.length, clicked: Boolean(target) };
    })()`);
    assert.ok(gridInfo.totalCells === 35 || gridInfo.totalCells === 42, `Expected 35 or 42 calendar cells, got ${gridInfo.totalCells}`);
    assert.equal(gridInfo.clicked, true);

    await app.session.evaluate(`(() => {
      const input = document.querySelector("#new-todo-title");
      if (!input) throw new Error("Missing #new-todo-title");
      input.value = "Déployer v2.1";
      input.dispatchEvent(new Event("input", { bubbles: true }));
    })()`);
    await clickButtonMatching(app.session, "^Ajouter$", ".agenda-card");

    await waitForCondition(
      app.session,
      `Boolean(document.querySelector(".day-cell.selected .event-chip")?.innerText.includes("Déployer v2.1"))`,
      2500,
    );
    const metaSaves = await getIpcCalls(app.session, "save_project_meta");
    assert.ok(metaSaves.length > 0, "Expected save_project_meta when scheduling task on calendar.");

    await clickButtonMatching(app.session, "Tableau", "main");
    await waitForCondition(app.session, `Boolean(document.querySelector('[data-kanban-col="in_progress"]'))`, 2000);
    await app.session.evaluate(`document.querySelector('[data-kanban-col="todo"] .step-btn')?.click()`);
    await waitForCondition(
      app.session,
      `Boolean(document.querySelector('[data-kanban-col="in_progress"] .kanban-card'))`,
      2000,
    );

    await pressCtrlShortcut(app.session, "1");
    await waitForCondition(
      app.session,
      `Boolean(document.querySelector('.tasks-card [data-ov-col="in_progress"] .stage-chip'))`,
      2500,
    );
    await clickButtonMatching(app.session, "Calendrier", ".tasks-card");
    await waitForCondition(app.session, `Boolean(document.querySelector(".tasks-card .month-grid"))`, 2000);

    await pressCtrlShortcut(app.session, "4");
    await clickButtonMatching(app.session, "Notes & Ressources", "main");
    await waitForCondition(app.session, `Boolean(document.querySelector("#project-summary"))`, 2000);
    await assertNoBrowserErrors(app.session);
  } finally {
    await app.close();
  }
});
