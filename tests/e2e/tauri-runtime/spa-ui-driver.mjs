/**
 * Opaque-box DOM and keyboard driver built over CDP primitives.
 */

export async function waitForCondition(session, predicateJs, timeoutMs = 4000) {
  const deadline = Date.now() + timeoutMs;
  while (Date.now() < deadline) {
    const result = await session.evaluate(`Boolean(${predicateJs})`);
    if (result) return true;
    await new Promise((resolve) => setTimeout(resolve, 45));
  }
  throw new Error(`Condition timed out after ${timeoutMs}ms: ${predicateJs}`);
}

export async function getIpcCalls(session, commandName) {
  const all = (await session.evaluate("window.__ELMAS_E2E__.getIpcCalls()")) || [];
  if (!commandName) return all;
  return all.filter((call) => call.cmd === commandName);
}

export async function clearIpcCalls(session) {
  await session.evaluate("window.__ELMAS_E2E__.clearIpcCalls()");
}

export async function setMockState(session, patch) {
  await session.evaluate(`window.__ELMAS_E2E__.setMockState(${JSON.stringify(patch)})`);
}

export async function getBodyText(session) {
  return (await session.evaluate("document.body.innerText")) || "";
}

export async function clickButtonMatching(session, patternSource, scopeSelector = "body") {
  const clicked = await session.evaluate(`(() => {
    const rx = new RegExp(${JSON.stringify(patternSource)}, "i");
    const root = document.querySelector(${JSON.stringify(scopeSelector)});
    if (!root) return false;
    const buttons = Array.from(root.querySelectorAll("button, [role='button']"));
    const target = buttons.find((btn) => {
      const rect = btn.getBoundingClientRect();
      if (rect.width === 0 || rect.height === 0) return false;
      const candidates = [btn.textContent, btn.getAttribute("aria-label"), btn.getAttribute("title")];
      return candidates.some((v) => typeof v === "string" && rx.test(v.trim()));
    });
    if (!target) return false;
    target.click();
    return true;
  })()`);
  if (!clicked) {
    throw new Error(`Visible button matching /${patternSource}/i not found in ${scopeSelector}.`);
  }
  await new Promise((resolve) => setTimeout(resolve, 90));
}

export async function pressCtrlShortcut(session, key) {
  await session.dispatchShortcut({ key, ctrlKey: true });
  await new Promise((resolve) => setTimeout(resolve, 110));
}

export async function pressKey(session, key) {
  await session.dispatchShortcut({ key });
  await new Promise((resolve) => setTimeout(resolve, 90));
}

export async function getActiveSectionInfo(session) {
  return session.evaluate(`(() => {
    const activeNav = document.querySelector("aside nav button.active, aside nav [aria-current='page']");
    const heading = document.querySelector("main h1, main h2");
    const activeTab = document.querySelector("main [role='tab'][aria-selected='true']");
    const headingParts = [
      heading ? heading.textContent.trim() : "",
      activeTab ? activeTab.textContent.trim() : "",
    ].filter(Boolean);
    return {
      activeNavText: activeNav ? activeNav.textContent.trim() : "",
      headingText: headingParts.join(" · "),
    };
  })()`);
}

export async function getVisibleSidebarLabels(session) {
  return session.evaluate(`(() => {
    const aside = document.querySelector("aside");
    if (!aside) return [];
    const buttons = Array.from(aside.querySelectorAll("nav button"));
    return buttons
      .filter((btn) => btn.getBoundingClientRect().height > 0)
      .map((btn) => btn.textContent.replace(/\\s+/g, " ").trim());
  })()`);
}

export async function openCommandPalette(session) {
  await pressCtrlShortcut(session, "k");
  await waitForCondition(
    session,
    `Boolean(document.querySelector('[role="dialog"] input, [aria-modal="true"] input, [data-command-palette] input, .command-palette input, .palette-backdrop input'))`,
    2500,
  );
}

export async function openSettingsDrawer(session) {
  await clickButtonMatching(session, "param[èe]tres|settings");
  await waitForCondition(
    session,
    `Boolean(document.querySelector('[role="dialog"], [aria-label*="param" i], .settings-drawer'))`,
    2500,
  );
}

export async function assertNoBrowserErrors(session) {
  const errors = [...session.consoleErrors, ...session.pageExceptions];
  if (errors.length > 0) {
    throw new Error(`Browser runtime errors detected:\n${errors.join("\n")}`);
  }
}
