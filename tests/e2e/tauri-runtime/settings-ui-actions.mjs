import {
  clickButtonMatching,
  openCommandPalette,
  openSettingsDrawer,
  pressKey,
  waitForCondition,
} from "./spa-ui-driver.mjs";

const DIALOG_SCOPE = '[role="dialog"], [aria-modal="true"], .settings-drawer';

/**
 * Toggles a module switch/checkbox inside the already-open Settings drawer.
 */
export async function toggleModuleControl(session, moduleName) {
  const toggled = await session.evaluate(`(() => {
    const rx = new RegExp(${JSON.stringify(moduleName)}, "i");
    const root = document.querySelector(${JSON.stringify(DIALOG_SCOPE)});
    if (!root) return false;
    const ctrlSel = "input[type='checkbox'], [role='switch'], button";
    const candidates = Array.from(root.querySelectorAll("label, .module-row, li, [role='switch'], [data-module]"));
    for (const el of candidates) {
      const labelText = [el.textContent, el.getAttribute("data-module"), el.getAttribute("aria-label")].join(" ");
      if (!rx.test(labelText)) continue;
      const controls = el.matches(ctrlSel) ? [el] : Array.from(el.querySelectorAll(ctrlSel));
      if (controls.length !== 1) continue;
      const input = controls[0];
      const rect = input.getBoundingClientRect();
      if (rect.width === 0 || rect.height === 0) continue;
      input.click();
      return true;
    }
    return false;
  })()`);
  if (!toggled) {
    throw new Error(`Module toggle control for "${moduleName}" not found in Settings.`);
  }
  await new Promise((resolve) => setTimeout(resolve, 110));
}

/**
 * Opens Settings, toggles the requested modules, and closes Settings with Escape.
 */
export async function setModulesInSettings(session, moduleNames) {
  await openSettingsDrawer(session);
  const tabClicked = await session.evaluate(`(() => {
    const root = document.querySelector(${JSON.stringify(DIALOG_SCOPE)});
    if (!root) return false;
    const btn = Array.from(root.querySelectorAll("button"))
      .find((b) => /modules/i.test(b.textContent || ""));
    if (btn) btn.click();
    return Boolean(btn);
  })()`);
  if (tabClicked) await new Promise((resolve) => setTimeout(resolve, 80));

  for (const name of moduleNames) {
    await toggleModuleControl(session, name);
  }
  await pressKey(session, "Escape");
  await new Promise((resolve) => setTimeout(resolve, 100));
}

/**
 * Selects an IDE value inside an open dialog (Settings or Onboarding) and saves if present.
 */
export async function selectIdeAndSave(session, ideValue) {
  const changed = await session.evaluate(`(() => {
    const root = document.querySelector(${JSON.stringify(DIALOG_SCOPE)}) || document.body;
    const select = Array.from(root.querySelectorAll("select")).find((s) =>
      Array.from(s.options).some((opt) => opt.value === ${JSON.stringify(ideValue)}),
    );
    if (select) {
      select.value = ${JSON.stringify(ideValue)};
      select.dispatchEvent(new Event("change", { bubbles: true }));
      return true;
    }
    const rx = new RegExp(${JSON.stringify(ideValue)}, "i");
    const btn = Array.from(root.querySelectorAll("button, label, [role='radio']"))
      .find((el) => rx.test(el.textContent || "") || rx.test(el.getAttribute("data-ide") || ""));
    if (!btn) return false;
    btn.click();
    return true;
  })()`);
  if (!changed) {
    throw new Error(`IDE selector for "${ideValue}" not found.`);
  }
  await new Promise((resolve) => setTimeout(resolve, 80));
  const hasSave = await session.evaluate(`Boolean(document.querySelector(${JSON.stringify(DIALOG_SCOPE)})?.querySelector("button[type='submit']") || Array.from(document.querySelectorAll("button")).find((b) => /enregistrer|sauvegarder|save|terminer|continuer/i.test(b.textContent || "")))`);
  if (hasSave) {
    await clickButtonMatching(session, "enregistrer|sauvegarder|save|terminer|continuer", DIALOG_SCOPE);
  }
}

/**
 * Triggers a Command Palette action matching the given query text.
 */
export async function executePaletteCommand(session, queryText) {
  await openCommandPalette(session);
  await session.typeText(queryText);
  await new Promise((resolve) => setTimeout(resolve, 100));
  await pressKey(session, "Enter");
  await waitForCondition(
    session,
    `!document.querySelector('[data-command-palette], .command-palette, .palette-backdrop')`,
    2000,
  ).catch(() => {});
  await new Promise((resolve) => setTimeout(resolve, 120));
}

/**
 * Toggles theme via Command Palette, adapting to single-toggle or explicit target labels.
 */
export async function toggleThemeViaPalette(session, preferredWord) {
  await openCommandPalette(session);
  await session.typeText(preferredWord);
  await new Promise((resolve) => setTimeout(resolve, 90));
  const hasOption = await session.evaluate(`(() => {
    const dialog = document.querySelector('[role="dialog"], [data-command-palette], .command-palette');
    if (!dialog) return false;
    return dialog.querySelectorAll('[role="option"], button.palette-item, li button').length > 0;
  })()`);
  if (!hasOption) {
    await session.evaluate(`(() => {
      const input = document.querySelector('[role="dialog"] input, [data-command-palette] input, .command-palette input');
      if (!input) return;
      input.value = "";
      input.dispatchEvent(new Event("input", { bubbles: true }));
    })()`);
    await session.typeText("thème");
    await new Promise((resolve) => setTimeout(resolve, 90));
  }
  await pressKey(session, "Enter");
  await new Promise((resolve) => setTimeout(resolve, 140));
}
