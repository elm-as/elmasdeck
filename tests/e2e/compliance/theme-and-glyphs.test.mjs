import assert from "node:assert/strict";
import fs from "node:fs";
import path from "node:path";
import test from "node:test";
import { createBaseMockState } from "../fixtures/domain-telemetry-fixtures.mjs";
import { openMockedSpaSession } from "../tauri-runtime/spa-test-harness.mjs";
import {
  REPO_ROOT,
  toRepoRelative,
  walkDirectoryFiles,
} from "./source-tree-scanner.mjs";

const SRC_DIR = path.join(REPO_ROOT, "src");
const RUST_SRC_DIR = path.join(REPO_ROOT, "src-tauri", "src");

const CONTRACTED_APP_ICONS = [
  "prev", "play", "pause", "next", "shuffle", "repeat", "repeat-one", "close",
  "external-link", "refresh", "plus", "minimize", "maximize", "restore",
  "arrow-up", "arrow-down", "search", "settings", "sun", "moon", "folder",
  "check", "command", "workspace", "overview", "admins", "netlify", "cloud",
  "projects", "health", "spotify", "discord",
];

const FORBIDDEN_UI_GLYPHS = ["⏮", "⏸", "⏭", "✕", "↗", "⇄", "↻", "▶", "＋", "↑", "↓"];

test("T1-R3-01: Zero legacy macOS blue or Cobalt Blue tokens in src/", () => {
  const files = walkDirectoryFiles(SRC_DIR, [".css", ".svelte", ".ts"]);
  const hits = [];
  const hexRx = /#(?:0a84ff|5eb0ff|96cbff|1d2635|388bfd|2563eb|60a5fa|1d4ed8|4c9aff)/gi;
  const rgbRx = /rgba?\(\s*(?:10[\s,]+132[\s,]+255|56[\s,]+139[\s,]+253|37[\s,]+99[\s,]+235)\b/gi;

  for (const file of files) {
    const content = fs.readFileSync(file, "utf8");
    const matched = [...(content.match(hexRx) || []), ...(content.match(rgbRx) || [])];
    if (matched.length > 0) hits.push(`${toRepoRelative(file)}: ${matched.join(", ")}`);
  }
  assert.deepEqual(hits, [], `Legacy blue palette references remain:\n${hits.join("\n")}`);
});

test("T1-R3-04: Bundled local fonts (Plus Jakarta Sans / Inter + JetBrains Mono) and zero Google Fonts CDN requests", async () => {
  const styleFiles = walkDirectoryFiles(path.join(SRC_DIR, "styles"), [".css"]);
  const cssBundle = styleFiles.map((f) => fs.readFileSync(f, "utf8")).join("\n");
  assert.match(cssBundle, /Plus Jakarta Sans|Inter/i, "Missing UI sans font in src/styles/");
  assert.match(cssBundle, /JetBrains Mono/i, "Missing JetBrains Mono font in src/styles/");
  assert.doesNotMatch(cssBundle, /fonts\.googleapis\.com|fonts\.gstatic\.com/i, "CDN font links forbidden.");

  const woff2Files = walkDirectoryFiles(path.join(REPO_ROOT, "build"), [".woff2"]);
  assert.ok(woff2Files.length > 0, "Expected bundled .woff2 font assets inside build/.");

  const app = await openMockedSpaSession(createBaseMockState());
  try {
    const cdnCalls = app.session.networkRequests.filter((r) =>
      /fonts\.googleapis\.com|fonts\.gstatic\.com/i.test(r.url),
    );
    assert.deepEqual(cdnCalls, [], `Unexpected external font CDN calls: ${JSON.stringify(cdnCalls)}`);
    const fonts = await app.session.evaluate(`(() => {
      const s = getComputedStyle(document.documentElement);
      return {
        sans: s.getPropertyValue("--font-sans").trim() || getComputedStyle(document.body).fontFamily,
        mono: s.getPropertyValue("--font-mono").trim(),
      };
    })()`);
    assert.match(fonts.sans, /Plus Jakarta Sans|Inter/i);
    assert.match(fonts.mono, /JetBrains Mono/i);
  } finally {
    await app.close();
  }
});

test("T1-R3-06: Unified AppIcon.svelte covers all 32 contracted icons and src/ has zero raw Unicode UI glyphs", () => {
  const shellDir = path.join(SRC_DIR, "domains", "shell");
  const appIconPath = path.join(shellDir, "AppIcon.svelte");
  const iconMapPath = path.join(shellDir, "app-icons.ts");
  assert.ok(fs.existsSync(appIconPath), "Missing unified icon component: src/domains/shell/AppIcon.svelte");

  let iconSource = fs.readFileSync(appIconPath, "utf8");
  if (fs.existsSync(iconMapPath)) {
    iconSource += `\n${fs.readFileSync(iconMapPath, "utf8")}`;
  }
  const missingIcons = CONTRACTED_APP_ICONS.filter((name) => {
    const quoted = iconSource.includes(`"${name}"`) || iconSource.includes(`'${name}'`);
    const bareKey = /^[a-z0-9]+$/.test(name) && new RegExp(`\\b${name}\\s*:`).test(iconSource);
    return !quoted && !bareKey;
  });
  assert.deepEqual(missingIcons, [], `AppIcon.svelte (+ app-icons.ts) missing icons: ${missingIcons.join(", ")}`);

  const frontFiles = walkDirectoryFiles(SRC_DIR, [".svelte", ".ts"]);
  const glyphHits = [];
  for (const file of frontFiles) {
    const content = fs.readFileSync(file, "utf8");
    const found = FORBIDDEN_UI_GLYPHS.filter((glyph) => content.includes(glyph));
    if (found.length > 0) glyphHits.push(`${toRepoRelative(file)}: ${found.join(" ")}`);
  }
  assert.deepEqual(glyphHits, [], `Raw Unicode UI glyphs found:\n${glyphHits.join("\n")}`);
});

test("T1-R4-01: Zero hardcoded DEFAULT_ROOT or personal C:\\Users\\elmas\\Desktop\\Projets path in src/ & src-tauri/src/", () => {
  const files = [
    ...walkDirectoryFiles(SRC_DIR, [".svelte", ".ts", ".css", ".html"]),
    ...walkDirectoryFiles(RUST_SRC_DIR, [".rs"]),
  ];
  const hits = [];
  const personalPathRx = /C:\\{1,2}Users\\{1,2}elmas\\{1,2}Desktop\\{1,2}Projets/i;

  for (const file of files) {
    const content = fs.readFileSync(file, "utf8");
    if (content.includes("DEFAULT_ROOT") || personalPathRx.test(content)) {
      hits.push(toRepoRelative(file));
    }
  }
  assert.deepEqual(hits, [], `Hardcoded DEFAULT_ROOT / personal workspace path found in:\n${hits.join("\n")}`);
});

function extractCssBlock(cssText, selectorPattern) {
  const match = selectorPattern.exec(cssText);
  if (!match) return "";
  let depth = 0;
  const start = cssText.indexOf("{", match.index);
  if (start < 0) return "";
  for (let i = start; i < cssText.length; i++) {
    if (cssText[i] === "{") depth += 1;
    else if (cssText[i] === "}") depth -= 1;
    if (depth === 0) return cssText.slice(start + 1, i);
  }
  return "";
}

function collectDefinedTokens(blockText) {
  const tokens = new Set();
  for (const m of blockText.matchAll(/(--[a-z0-9-]+)\s*:/gi)) {
    tokens.add(m[1]);
  }
  return tokens;
}

test("T2-R3-03: Light theme defines all referenced CSS tokens with zero undefined --border-subtle or dark-only surfaces", async () => {
  const cssFiles = walkDirectoryFiles(SRC_DIR, [".css", ".svelte"]);
  const themeText = walkDirectoryFiles(path.join(SRC_DIR, "styles"), [".css"])
    .map((f) => fs.readFileSync(f, "utf8"))
    .join("\n");
  assert.match(themeText, /\[data-theme=["']light["']\]/, "Missing [data-theme=\"light\"] CSS block.");
  assert.match(themeText, /--border-subtle\s*:/, "Missing --border-subtle token definition.");

  const allRefs = new Set();
  for (const file of cssFiles) {
    const content = fs.readFileSync(file, "utf8");
    for (const match of content.matchAll(/var\(\s*(--[a-z0-9-]+)/gi)) {
      allRefs.add(match[1]);
    }
  }

  const definedVars = collectDefinedTokens(themeText);
  const undefinedVars = [...allRefs].filter((v) => !definedVars.has(v));
  assert.deepEqual(undefinedVars, [], `Undefined CSS custom properties: ${undefinedVars.join(", ")}`);

  const darkBlock = extractCssBlock(themeText, /\[data-theme=["']dark["']\]/);
  const lightBlock = extractCssBlock(themeText, /\[data-theme=["']light["']\]/);
  const lightTokens = collectDefinedTokens(lightBlock);
  const colorPrefixRx = /^--(bg|border|text|accent|status|chart|cover|scrollbar|shadow|highlight|spotify)-/;
  const missingLightOverrides = [...collectDefinedTokens(darkBlock)]
    .filter((token) => colorPrefixRx.test(token) && !lightTokens.has(token));
  assert.deepEqual(missingLightOverrides, [], `Tokens missing light-theme override: ${missingLightOverrides.join(", ")}`);

  const app = await openMockedSpaSession(createBaseMockState({
    settings: { ...createBaseMockState().settings, theme: "light" },
  }));
  try {
    const lightCheck = await app.session.evaluate(`(() => {
      const s = getComputedStyle(document.documentElement);
      return {
        theme: document.documentElement.dataset.theme || "",
        bgCanvas: s.getPropertyValue("--bg-canvas").trim(),
        borderSubtle: s.getPropertyValue("--border-subtle").trim(),
      };
    })()`);
    assert.equal(lightCheck.theme, "light");
    assert.ok(lightCheck.borderSubtle.length > 0, "--border-subtle must resolve in light theme.");
  } finally {
    await app.close();
  }
});

function findButtonTagEnd(content, startIdx) {
  let braceDepth = 0;
  let quote = "";
  for (let i = startIdx; i < content.length; i++) {
    const ch = content[i];
    if (quote) {
      if (ch === quote && content[i - 1] !== "\\") quote = "";
      continue;
    }
    if (ch === "\"" || ch === "'" || ch === "`") {
      quote = ch;
      continue;
    }
    if (ch === "{") braceDepth += 1;
    else if (ch === "}" && braceDepth > 0) braceDepth -= 1;
    else if (ch === ">" && braceDepth === 0) return i;
  }
  return -1;
}

function extractButtonBodies(content) {
  const bodies = [];
  const openRx = /<button\b/gi;
  let match = openRx.exec(content);
  while (match) {
    const tagEnd = findButtonTagEnd(content, match.index + match[0].length);
    if (tagEnd < 0) break;
    if (content[tagEnd - 1] !== "/") {
      const closeIdx = content.indexOf("</button>", tagEnd + 1);
      if (closeIdx >= 0) bodies.push(content.slice(tagEnd + 1, closeIdx));
    }
    match = openRx.exec(content);
  }
  return bodies;
}

test("T2-R3-04: Em-dash permitted in missing-data cells while rejected inside interactive buttons", async () => {
  const svelteFiles = walkDirectoryFiles(SRC_DIR, [".svelte"]);
  const buttonViolations = [];

  for (const file of svelteFiles) {
    const content = fs.readFileSync(file, "utf8");
    for (const body of extractButtonBodies(content)) {
      const withoutSrOnly = body.replace(/<span[^>]*sr-only[^>]*>[\s\S]*?<\/span>/gi, "");
      const innerText = withoutSrOnly.replace(/<[^>]+>/g, "").trim();
      if (innerText === "—") {
        buttonViolations.push(`${toRepoRelative(file)}: <button> uses raw "—" glyph`);
      }
    }
  }
  assert.deepEqual(buttonViolations, [], `Interactive buttons with raw em-dash:\n${buttonViolations.join("\n")}`);

  const app = await openMockedSpaSession(createBaseMockState());
  try {
    const domButtonDash = await app.session.evaluate(`(() => {
      return Array.from(document.querySelectorAll("button"))
        .filter((b) => b.textContent.trim() === "—")
        .map((b) => b.getAttribute("title") || b.className || "button");
    })()`);
    assert.deepEqual(domButtonDash, [], `Rendered buttons using "—": ${domButtonDash.join(", ")}`);
  } finally {
    await app.close();
  }
});
