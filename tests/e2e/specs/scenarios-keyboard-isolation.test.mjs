import assert from "node:assert/strict";
import test from "node:test";
import {
  EMPTY_NOW_PLAYING,
  createBaseMockState,
} from "../fixtures/domain-telemetry-fixtures.mjs";
import {
  executePaletteCommand,
  toggleThemeViaPalette,
} from "../tauri-runtime/settings-ui-actions.mjs";
import { openMockedSpaSession } from "../tauri-runtime/spa-test-harness.mjs";
import {
  assertNoBrowserErrors,
  clearIpcCalls,
  clickButtonMatching,
  getActiveSectionInfo,
  getBodyText,
  getIpcCalls,
  openSettingsDrawer,
  pressCtrlShortcut,
  pressKey,
  setMockState,
  waitForCondition,
} from "../tauri-runtime/spa-ui-driver.mjs";

const INTERSTELLAR_PLAYING = {
  active: true,
  title: "Interstellar",
  artist: "Hans Zimmer",
  album: "Interstellar OST",
  status: "Playing",
  source: "Spotify.exe",
  thumbnail: null,
};

test("T4-04: Simultaneous Music + YouTube Playback Isolation across Play/Pause/Stop", async () => {
  const app = await openMockedSpaSession(createBaseMockState({ nowPlaying: INTERSTELLAR_PLAYING }));
  try {
    await waitForCondition(app.session, `document.body.innerText.includes("Interstellar")`, 3500);
    await waitForCondition(app.session, `Boolean(document.querySelector('.now-card .ctrl.play[aria-label="Pause"]'))`, 2000);
    await clickButtonMatching(app.session, "suivant|next", ".now-card");
    const mediaCalls = await getIpcCalls(app.session, "send_media_command");
    assert.ok(mediaCalls.some((c) => c.args?.action === "next"));

    await setMockState(app.session, { nowPlaying: { ...INTERSTELLAR_PLAYING, status: "Paused" } });
    await waitForCondition(
      app.session,
      `Boolean(document.querySelector('.now-card .ctrl.play[aria-label="Lecture"]'))`,
      6000,
    );
    assert.match(await getBodyText(app.session), /Interstellar/);

    await setMockState(app.session, { nowPlaying: EMPTY_NOW_PLAYING });
    await waitForCondition(app.session, `document.body.innerText.includes("Aucune lecture")`, 6000);
    assert.doesNotMatch(await getBodyText(app.session), /YouTube/i);
    await assertNoBrowserErrors(app.session);
  } finally {
    await app.close();
  }
});

test("T4-05: Full Keyboard-Driven Operator Workflow without mouse clicks", async () => {
  const app = await openMockedSpaSession(createBaseMockState());
  try {
    await toggleThemeViaPalette(app.session, "clair");
    assert.equal(await app.session.evaluate("document.documentElement.dataset.theme"), "light");

    await executePaletteCommand(app.session, "projets");
    assert.match((await getActiveSectionInfo(app.session)).activeNavText, /projets/i);

    await pressCtrlShortcut(app.session, "1");
    assert.match((await getActiveSectionInfo(app.session)).activeNavText, /ensemble|overview/i);
    await pressCtrlShortcut(app.session, "2");
    assert.match((await getActiveSectionInfo(app.session)).activeNavText, /infrastructure/i);
    await pressCtrlShortcut(app.session, "3");
    assert.match((await getActiveSectionInfo(app.session)).activeNavText, /consoles/i);
    await pressCtrlShortcut(app.session, "4");
    assert.match((await getActiveSectionInfo(app.session)).activeNavText, /projets/i);
    await pressCtrlShortcut(app.session, "5");
    assert.match((await getActiveSectionInfo(app.session)).activeNavText, /applications/i);

    await executePaletteCommand(app.session, "paramètres");
    await waitForCondition(app.session, `Boolean(document.querySelector('[role="dialog"], .settings-drawer'))`, 2000);
    await pressKey(app.session, "Escape");
    await waitForCondition(app.session, `!document.querySelector('[role="dialog"], .settings-drawer')`, 2000);
    await assertNoBrowserErrors(app.session);
  } finally {
    await app.close();
  }
});

test("T4-06: Native Embedded Webview + Modal/Drawer Overlay Coordination", async () => {
  const app = await openMockedSpaSession(createBaseMockState());
  try {
    await clickButtonMatching(app.session, "consoles", "aside");
    await clickButtonMatching(app.session, "elmas-web|ouvrir", "main");
    const mountedMain = await getIpcCalls(app.session, "mount_embedded_view");
    assert.ok(mountedMain.length > 0, "Expected mount_embedded_view for /admin portal.");

    await clearIpcCalls(app.session);
    await pressCtrlShortcut(app.session, "k");
    await waitForCondition(app.session, `Boolean(document.querySelector('[role="dialog"]'))`, 2000);
    assert.ok((await getIpcCalls(app.session, "hide_all_embedded_views")).length > 0);
    await pressKey(app.session, "Escape");

    await clickButtonMatching(app.session, "discord", "aside");
    await clearIpcCalls(app.session);
    await openSettingsDrawer(app.session);
    assert.ok((await getIpcCalls(app.session, "hide_all_embedded_views")).length > 0);
    await pressKey(app.session, "Escape");
    await assertNoBrowserErrors(app.session);
  } finally {
    await app.close();
  }
});
