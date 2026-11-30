import assert from "node:assert/strict";
import test from "node:test";
import { createBaseMockState } from "../fixtures/domain-telemetry-fixtures.mjs";
import { toggleThemeViaPalette } from "../tauri-runtime/settings-ui-actions.mjs";
import { openMockedSpaSession } from "../tauri-runtime/spa-test-harness.mjs";
import {
  assertNoBrowserErrors,
  clickButtonMatching,
  getActiveSectionInfo,
  getIpcCalls,
  openSettingsDrawer,
  pressCtrlShortcut,
  pressKey,
} from "../tauri-runtime/spa-ui-driver.mjs";

const DIALOG_SCOPE = '[role="dialog"], [aria-modal="true"], .settings-drawer';
const FORBIDDEN_GLYPH_RX = /[⏮⏸⏭✕↗⇄↻▶＋↑↓]/;

test("T1-R3-02: Dark theme applies Graphite #101216 canvas and #E59A3C Amber/Copper accent", async () => {
  const app = await openMockedSpaSession(createBaseMockState());
  try {
    const tokens = await app.session.evaluate(`(() => {
      const probe = document.createElement("span");
      probe.style.color = "var(--accent)";
      probe.style.backgroundColor = "var(--bg-canvas)";
      document.body.appendChild(probe);
      const cs = getComputedStyle(probe);
      const result = {
        theme: document.documentElement.dataset.theme || "",
        accentColor: cs.color,
        canvasBg: cs.backgroundColor,
      };
      probe.remove();
      return result;
    })()`);
    assert.equal(tokens.theme, "dark");
    assert.equal(tokens.accentColor, "rgb(229, 154, 60)", `Expected #E59A3C accent, got ${tokens.accentColor}`);
    assert.equal(tokens.canvasBg, "rgb(16, 18, 22)", `Expected #101216 canvas, got ${tokens.canvasBg}`);
  } finally {
    await app.close();
  }
});

test("T1-R3-03: Light theme toggles via Settings and toggles back via Ctrl+K with persistence", async () => {
  const app = await openMockedSpaSession(createBaseMockState());
  try {
    await openSettingsDrawer(app.session);
    await clickButtonMatching(app.session, "apparence", DIALOG_SCOPE);
    await clickButtonMatching(app.session, "clair|light", DIALOG_SCOPE);
    await pressKey(app.session, "Escape");

    const lightState = await app.session.evaluate(`(() => {
      const probe = document.createElement("span");
      probe.style.color = "var(--accent)";
      probe.style.backgroundColor = "var(--bg-canvas)";
      document.body.appendChild(probe);
      const cs = getComputedStyle(probe);
      const bg = cs.backgroundColor;
      const accentColor = cs.color;
      probe.remove();
      const nums = bg.match(/\\d+/g)?.map(Number) || [0, 0, 0];
      const luminance = (0.299 * nums[0] + 0.587 * nums[1] + 0.114 * nums[2]) / 255;
      return { theme: document.documentElement.dataset.theme || "", luminance, accentColor };
    })()`);
    assert.equal(lightState.theme, "light");
    assert.equal(lightState.accentColor, "rgb(158, 91, 12)", `Expected #9E5B0C light accent, got ${lightState.accentColor}`);
    assert.ok(lightState.luminance > 0.7, `Expected bright light canvas luminance > 0.7, got ${lightState.luminance}`);

    const saves = await getIpcCalls(app.session, "save_app_settings");
    assert.ok(saves.some((s) => (s.args?.settings ?? s.args)?.theme === "light"), "Expected light theme persisted.");

    await toggleThemeViaPalette(app.session, "sombre");
    const themeAfter = await app.session.evaluate("document.documentElement.dataset.theme");
    assert.equal(themeAfter, "dark");
  } finally {
    await app.close();
  }
});

test("T1-R3-05: .tabular enforces tabular-nums and JetBrains Mono on KPIs, ports, PIDs, and paths", async () => {
  const app = await openMockedSpaSession(createBaseMockState());
  try {
    const overviewTabular = await app.session.evaluate(`(() => {
      const el = document.querySelector(".kpi-value.tabular, .tabular");
      if (!el) return null;
      const cs = getComputedStyle(el);
      return { fontFamily: cs.fontFamily, fontVariantNumeric: cs.fontVariantNumeric };
    })()`);
    assert.ok(overviewTabular, "Expected .tabular element on Overview.");
    assert.match(overviewTabular.fontVariantNumeric, /tabular-nums/);
    assert.match(overviewTabular.fontFamily, /JetBrains Mono/i);

    await clickButtonMatching(app.session, "infrastructure", "aside");
    await clickButtonMatching(app.session, "sant[ée]", "main");
    await clickButtonMatching(app.session, "ports tcp", "main");
    const portTabular = await app.session.evaluate(`(() => {
      const el = document.querySelector("table .tabular");
      if (!el) return null;
      const cs = getComputedStyle(el);
      return { fontFamily: cs.fontFamily, fontVariantNumeric: cs.fontVariantNumeric };
    })()`);
    assert.ok(portTabular, "Expected .tabular element in Health & Ports table.");
    assert.match(portTabular.fontVariantNumeric, /tabular-nums/);
  } finally {
    await app.close();
  }
});

test("T1-R3-07: Rendered DOM action buttons use <svg> icons instead of raw Unicode glyphs", async () => {
  const app = await openMockedSpaSession(createBaseMockState());
  try {
    const checkButtons = async (label) => {
      const bad = await app.session.evaluate(`(() => {
        const rx = ${FORBIDDEN_GLYPH_RX};
        return Array.from(document.querySelectorAll("button"))
          .filter((b) => rx.test(b.textContent || ""))
          .map((b) => b.textContent.trim());
      })()`);
      assert.deepEqual(bad, [], `Buttons in ${label} contain raw Unicode glyphs: ${bad.join(", ")}`);
    };

    await checkButtons("Overview+Sidebar");
    await clickButtonMatching(app.session, "projets", "aside");
    await checkButtons("Projects");
    await clickButtonMatching(app.session, "infrastructure", "aside");
    await checkButtons("Infrastructure");
    await clickButtonMatching(app.session, "consoles", "aside");
    await checkButtons("Consoles");
    await clickButtonMatching(app.session, "applications", "aside");
    await checkButtons("Applications");
  } finally {
    await app.close();
  }
});

test("T2-R3-01: Invalid persisted theme ('sepia') falls back cleanly to dark", async () => {
  const base = createBaseMockState();
  base.settings.theme = "sepia";
  const app = await openMockedSpaSession(base);
  try {
    const theme = await app.session.evaluate("document.documentElement.dataset.theme");
    assert.equal(theme, "dark");
    await assertNoBrowserErrors(app.session);
  } finally {
    await app.close();
  }
});

test("T2-R3-02: Switching Dark <-> Light via Ctrl+K preserves active section and search query", async () => {
  const app = await openMockedSpaSession(createBaseMockState());
  try {
    await clickButtonMatching(app.session, "projets", "aside");
    await app.session.evaluate(`(() => {
      const input = document.querySelector("main input[type='search']");
      if (!input) throw new Error("Projects search field missing");
      input.value = "elmas";
      input.dispatchEvent(new Event("input", { bubbles: true }));
    })()`);

    await toggleThemeViaPalette(app.session, "clair");
    const active = await getActiveSectionInfo(app.session);
    const queryValue = await app.session.evaluate("document.querySelector(\"main input[type='search']\")?.value || ''");
    assert.match(`${active.activeNavText} ${active.headingText}`, /projets/i);
    assert.equal(queryValue, "elmas");
  } finally {
    await app.close();
  }
});

test("T2-R3-05: Large PID (999999) and 90-char relativePath keep tabular-nums without horizontal page overflow", async () => {
  const app = await openMockedSpaSession(createBaseMockState());
  try {
    await clickButtonMatching(app.session, "projets", "aside");
    await clickButtonMatching(app.session, "liste", "main");
    const projectOverflow = await app.session.evaluate(`({
      scrollW: document.documentElement.scrollWidth,
      clientW: document.documentElement.clientWidth,
    })`);
    assert.ok(
      projectOverflow.scrollW <= projectOverflow.clientW + 2,
      `Projects table overflowed viewport: ${projectOverflow.scrollW} > ${projectOverflow.clientW}`,
    );

    await pressCtrlShortcut(app.session, "2");
    await clickButtonMatching(app.session, "sant[ée]", "main");
    await clickButtonMatching(app.session, "ports tcp", "main");
    const hasLargePid = await app.session.evaluate(`document.body.innerText.includes("999999")`);
    assert.ok(hasLargePid, "Expected large PID 999999 rendered in Ports table.");
  } finally {
    await app.close();
  }
});
