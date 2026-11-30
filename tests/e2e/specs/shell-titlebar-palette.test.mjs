import assert from "node:assert/strict";
import test from "node:test";
import { createBaseMockState } from "../fixtures/domain-telemetry-fixtures.mjs";
import {
  createFirstLaunchSettings,
  createMultiWorkspaceSettings,
} from "../fixtures/settings-and-workspaces.mjs";
import { executePaletteCommand, selectIdeAndSave } from "../tauri-runtime/settings-ui-actions.mjs";
import { openMockedSpaSession } from "../tauri-runtime/spa-test-harness.mjs";
import {
  assertNoBrowserErrors,
  clearIpcCalls,
  clickButtonMatching,
  getActiveSectionInfo,
  getBodyText,
  getIpcCalls,
  openCommandPalette,
  openSettingsDrawer,
  pressKey,
  setMockState,
  waitForCondition,
} from "../tauri-runtime/spa-ui-driver.mjs";

const DIALOG_SCOPE = '[role="dialog"], [aria-modal="true"], .settings-drawer';

test("T1-R2-02: TopBar custom titlebar has drag region, compact-viewport fit, and WindowControls IPC", async () => {
  const app = await openMockedSpaSession(createBaseMockState());
  try {
    const inspectTitlebar = () =>
      app.session.evaluate(`(() => {
        const header = document.querySelector("header");
        if (!header) return null;
        const dragRegion = header.matches("[data-tauri-drag-region]")
          ? header
          : header.querySelector("[data-tauri-drag-region]");
        const buttons = Array.from(header.querySelectorAll("button"));
        const findBtn = (rx) => buttons.find((b) => rx.test([b.getAttribute("aria-label"), b.getAttribute("title"), b.textContent].join(" ")));
        const controls = [findBtn(/r[ée]duire|minimize/i), findBtn(/agrandir|maximize|restaurer|restore/i), findBtn(/fermer|close/i)];
        const vw = document.documentElement.clientWidth;
        const controlsVisible = controls.every((btn) => {
          if (!btn) return false;
          const r = btn.getBoundingClientRect();
          return r.width > 0 && r.height > 0 && r.left >= 0 && r.right <= vw + 0.5;
        });
        const closeRect = controls[2]?.getBoundingClientRect();
        return {
          hasDragRegion: Boolean(dragRegion),
          controlsVisible,
          closeRightAligned: closeRect ? closeRect.right >= header.getBoundingClientRect().right - 32 : false,
          noHorizontalOverflow: document.documentElement.scrollWidth <= vw,
        };
      })()`);

    const layout = await inspectTitlebar();
    assert.ok(layout?.hasDragRegion, "TopBar must include [data-tauri-drag-region].");
    assert.ok(layout.controlsVisible, "WindowControls minimize/maximize/close buttons must be visible inside viewport.");
    assert.ok(layout.closeRightAligned, "WindowControls close button must be aligned on the right.");

    for (const [vw, vh] of [[1024, 680], [1200, 740]]) {
      await app.session.setViewport(vw, vh);
      const compact = await inspectTitlebar();
      assert.ok(compact?.controlsVisible, `WindowControls clipped or invisible at ${vw}x${vh}.`);
      assert.ok(compact?.noHorizontalOverflow, `Horizontal overflow detected at ${vw}x${vh}.`);
    }

    await clickButtonMatching(app.session, "r[ée]duire|minimize", "header");
    await clickButtonMatching(app.session, "agrandir|maximize|restaurer|restore", "header");
    await clickButtonMatching(app.session, "fermer|close", "header");

    const calls = (await getIpcCalls(app.session)).map((c) => c.cmd);
    assert.ok(calls.includes("plugin:window|minimize"), "Expected plugin:window|minimize call.");
    assert.ok(
      calls.includes("plugin:window|toggle_maximize") || calls.includes("plugin:window|maximize"),
      "Expected plugin:window|toggle_maximize call.",
    );
    assert.ok(calls.includes("plugin:window|close"), "Expected plugin:window|close call.");
    await assertNoBrowserErrors(app.session);
  } finally {
    await app.close();
  }
});

test("T1-R2-03: TopBar is freed of technical root input, IDE select, and Netlify pill", async () => {
  const app = await openMockedSpaSession(createBaseMockState());
  try {
    const headerAudit = await app.session.evaluate(`(() => {
      const header = document.querySelector("header");
      if (!header) return null;
      return {
        textInputCount: header.querySelectorAll("input[type='text'], input:not([type])").length,
        selectCount: header.querySelectorAll("select").length,
        text: header.innerText,
      };
    })()`);
    assert.ok(headerAudit, "Expected <header> element.");
    assert.equal(headerAudit.textInputCount, 0, "TopBar must not contain root path <input>.");
    assert.equal(headerAudit.selectCount, 0, "TopBar must not contain IDE <select>.");
    assert.doesNotMatch(headerAudit.text, /Netlify hors ligne|elmas-studio/i, "TopBar must not host Netlify status pill.");
    assert.match(headerAudit.text, /Ctrl\s*\+?\s*K|Studio Alpha/i, "TopBar should expose Ctrl+K trigger or workspace badge.");
  } finally {
    await app.close();
  }
});

test("T1-R2-04: Command Palette (Ctrl+K) opens, filters 'santé', and navigates on Enter", async () => {
  const app = await openMockedSpaSession(createBaseMockState());
  try {
    await executePaletteCommand(app.session, "santé");
    const active = await getActiveSectionInfo(app.session);
    assert.match(`${active.activeNavText} ${active.headingText}`, /sant[ée]|ports/i);
    await assertNoBrowserErrors(app.session);
  } finally {
    await app.close();
  }
});

test("T1-R2-05: Settings drawer opens and persists edited default IDE via save_app_settings", async () => {
  const app = await openMockedSpaSession(createBaseMockState());
  try {
    await clearIpcCalls(app.session);
    await openSettingsDrawer(app.session);
    await selectIdeAndSave(app.session, "code");

    const saves = await getIpcCalls(app.session, "save_app_settings");
    assert.ok(saves.length > 0, "Expected save_app_settings IPC invocation.");
    const latest = saves.at(-1).args?.settings ?? saves.at(-1).args;
    const activeWs = latest.workspaces?.find((w) => w.id === latest.activeWorkspaceId) ?? latest.workspaces?.[0];
    assert.equal(activeWs?.defaultIde, "code");
  } finally {
    await app.close();
  }
});

test("T1-R2-06: Multi-workspace add via pick_workspace_folder and switch rescans target root", async () => {
  const app = await openMockedSpaSession(createBaseMockState({ pickFolderResult: "D:\\Work\\ClientB" }));
  try {
    await openSettingsDrawer(app.session);
    await clearIpcCalls(app.session);
    await clickButtonMatching(app.session, "ajouter.*workspace|nouveau workspace|\\+ workspace", DIALOG_SCOPE);

    const picks = await getIpcCalls(app.session, "pick_workspace_folder");
    assert.ok(picks.length > 0, "Expected pick_workspace_folder call when adding workspace.");

    await waitForCondition(
      app.session,
      `window.__ELMAS_E2E__.getPersistedSettings().workspaces.length >= 2`,
      3000,
    ).catch(async () => {
      await clickButtonMatching(app.session, "enregistrer|ajouter|valider|save", DIALOG_SCOPE);
    });

    const saves = await getIpcCalls(app.session, "save_app_settings");
    assert.ok(saves.length > 0, "Expected save_app_settings with added workspace.");
    const latest = saves.at(-1).args?.settings ?? saves.at(-1).args;
    assert.ok(latest.workspaces.length >= 2, "Expected at least 2 workspaces after add.");
  } finally {
    await app.close();
  }
});

test("T2-R2-01: Zero workspaces triggers OnboardingModal without scanning empty string", async () => {
  const state = createBaseMockState({
    settings: createFirstLaunchSettings({ onboardingCompleted: true, workspaces: [], activeWorkspaceId: null }),
  });
  const app = await openMockedSpaSession(state);
  try {
    const hasDialog = await app.session.evaluate(
      `Boolean(document.querySelector('#onboarding-title, [aria-labelledby="onboarding-title"], [data-onboarding], .onboarding-modal'))`,
    );
    assert.ok(hasDialog, "Expected Onboarding modal when workspaces list is empty.");
    const scans = await getIpcCalls(app.session, "scan_workspace_projects");
    const emptyScans = scans.filter((s) => !String(s.args?.rootPath || s.args?.root_path || "").trim());
    assert.deepEqual(emptyScans, [], "Must never call scan_workspace_projects with empty rootPath.");
  } finally {
    await app.close();
  }
});

test("T2-R2-02: Deleting active workspace switches to remaining, deleting last opens Onboarding", async () => {
  const app = await openMockedSpaSession(createBaseMockState({ settings: createMultiWorkspaceSettings() }));
  try {
    await openSettingsDrawer(app.session);
    await clickButtonMatching(app.session, "supprimer|delete|retirer", DIALOG_SCOPE);
    await waitForCondition(
      app.session,
      `window.__ELMAS_E2E__.getPersistedSettings().workspaces.length === 1`,
      2500,
    );
    await clickButtonMatching(app.session, "supprimer|delete|retirer", DIALOG_SCOPE);
    await waitForCondition(
      app.session,
      `window.__ELMAS_E2E__.getPersistedSettings().workspaces.length === 0`,
      2500,
    );
    await waitForCondition(
      app.session,
      `Boolean(document.querySelector('#onboarding-title, [aria-labelledby="onboarding-title"], [data-onboarding], .onboarding-modal'))`,
      2500,
    );
    const body = await getBodyText(app.session);
    assert.match(body, /configurer votre workspace/i, "Expected Onboarding prompt after deleting final workspace.");
  } finally {
    await app.close();
  }
});

test("T2-R2-04: Command Palette handles zero-match query cleanly and matches NETLIFY case-insensitively", async () => {
  const app = await openMockedSpaSession(createBaseMockState());
  try {
    await openCommandPalette(app.session);
    await app.session.typeText("zzzz-not-found");
    await new Promise((resolve) => setTimeout(resolve, 100));
    const emptyText = await app.session.evaluate(
      `document.querySelector('[role="dialog"], [data-command-palette], .command-palette')?.innerText || ""`,
    );
    assert.match(emptyText, /aucun|résultat|no match/i, "Expected clean empty state in Command Palette.");

    await pressKey(app.session, "Escape");
    await executePaletteCommand(app.session, "NETLIFY");
    const active = await getActiveSectionInfo(app.session);
    assert.match(`${active.activeNavText} ${active.headingText}`, /netlify/i);
    await assertNoBrowserErrors(app.session);
  } finally {
    await app.close();
  }
});

test("T2-R2-05: Window maximize button updates state and icon/label when maximized", async () => {
  const app = await openMockedSpaSession(createBaseMockState());
  try {
    await setMockState(app.session, {});
    const beforeLabel = await app.session.evaluate(`(() => {
      const btn = Array.from(document.querySelectorAll("header button"))
        .find((b) => /agrandir|maximize|restaurer|restore/i.test([b.getAttribute("aria-label"), b.getAttribute("title")].join(" ")));
      return btn ? [btn.getAttribute("aria-label"), btn.getAttribute("title"), btn.innerHTML].join("|") : "";
    })()`);
    assert.ok(beforeLabel.length > 0, "Expected maximize button in TopBar WindowControls.");

    await clickButtonMatching(app.session, "agrandir|maximize", "header");
    await new Promise((resolve) => setTimeout(resolve, 120));
    const winState = await app.session.evaluate("window.__ELMAS_E2E__.getWindowState()");
    assert.equal(winState.isMaximized, true, "Expected mocked window state to become maximized.");

    const afterLabel = await app.session.evaluate(`(() => {
      const btn = Array.from(document.querySelectorAll("header button"))
        .find((b) => /agrandir|maximize|restaurer|restore/i.test([b.getAttribute("aria-label"), b.getAttribute("title")].join(" ")));
      return btn ? [btn.getAttribute("aria-label"), btn.getAttribute("title"), btn.innerHTML].join("|") : "";
    })()`);
    assert.notEqual(afterLabel, beforeLabel, "Maximize button label/title/icon must update when maximized.");
    assert.match(afterLabel, /restaurer|restore/i, "Expected restore label/title on maximized window button.");
  } finally {
    await app.close();
  }
});
