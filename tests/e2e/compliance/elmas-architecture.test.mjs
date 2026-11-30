import assert from "node:assert/strict";
import { spawnSync } from "node:child_process";
import fs from "node:fs";
import path from "node:path";
import test from "node:test";
import {
  REPO_ROOT,
  countPhysicalLines,
  findForbiddenDirSegment,
  isLineCountCompliant,
  toRepoRelative,
  walkDirectoryFiles,
  walkSubdirectories,
} from "./source-tree-scanner.mjs";

const SRC_DIR = path.join(REPO_ROOT, "src");
const RUST_SRC_DIR = path.join(REPO_ROOT, "src-tauri", "src");
const E2E_DIR = path.join(REPO_ROOT, "tests", "e2e");

let cachedPnpmCheck = null;
function runPnpmCheckOnce() {
  if (cachedPnpmCheck) return cachedPnpmCheck;
  cachedPnpmCheck = spawnSync("pnpm", ["check"], {
    cwd: REPO_ROOT,
    shell: process.platform === "win32",
    encoding: "utf8",
  });
  return cachedPnpmCheck;
}

function collectLineViolations(files, maxLines) {
  const violations = [];
  for (const file of files) {
    const content = fs.readFileSync(file, "utf8");
    const count = countPhysicalLines(content);
    if (count > maxLines) {
      violations.push(`${toRepoRelative(file)} (${count} lines > ${maxLines})`);
    }
  }
  return violations;
}

test("T1-R5-01: Strict <= 350 physical lines across src/ & src-tauri/src/ (+page.svelte <= 300)", () => {
  const srcFiles = walkDirectoryFiles(SRC_DIR, [".ts", ".svelte", ".css"]);
  const rustFiles = walkDirectoryFiles(RUST_SRC_DIR, [".rs"]);
  const violations = collectLineViolations([...srcFiles, ...rustFiles], 350);

  const pagePath = path.join(SRC_DIR, "routes", "+page.svelte");
  const pageLines = countPhysicalLines(fs.readFileSync(pagePath, "utf8"));
  if (pageLines > 300) {
    violations.push(`src/routes/+page.svelte (${pageLines} lines > 300)`);
  }
  assert.deepEqual(violations, [], `Line-limit violations:\n${violations.join("\n")}`);
});

test("T1-R5-02: Domain-based directory layout with zero utils/helpers/misc/common/ui folders", () => {
  const allDirs = [
    ...walkSubdirectories(SRC_DIR),
    ...walkSubdirectories(RUST_SRC_DIR),
    ...walkSubdirectories(E2E_DIR),
  ];
  const forbidden = allDirs
    .map((dir) => toRepoRelative(dir))
    .filter((rel) => findForbiddenDirSegment(rel) !== null);
  assert.deepEqual(forbidden, [], `Forbidden catch-all folders found: ${forbidden.join(", ")}`);
});

test("T1-R5-03: Domain file naming casing consistency and zero generic filenames", () => {
  const domainFiles = walkDirectoryFiles(path.join(SRC_DIR, "domains"), [".svelte", ".ts", ".css"]);
  const badNames = [];
  const forbiddenBase = /^(utils|helpers|misc|common|temp|final|.*-v2|new-?table|table2)\./i;

  for (const file of domainFiles) {
    const base = path.basename(file);
    if (forbiddenBase.test(base)) badNames.push(`${toRepoRelative(file)} (forbidden generic name)`);
    if (base.endsWith(".svelte") && !/^[A-Z][A-Za-z0-9]*\.svelte$/.test(base)) {
      badNames.push(`${toRepoRelative(file)} (component must be PascalCase.svelte)`);
    }
    if ((base.endsWith(".ts") || base.endsWith(".css")) && !/^[a-z0-9]+(-[a-z0-9]+)*(\.svelte)?\.(ts|css)$/.test(base)) {
      badNames.push(`${toRepoRelative(file)} (module must be kebab-case)`);
    }
  }
  assert.deepEqual(badNames, [], `Naming violations:\n${badNames.join("\n")}`);
});

test("T1-R5-04: Graphite & Amber/Copper #E59A3C identity with zero generic SaaS purple/indigo or Cobalt Blue", () => {
  const styleFiles = walkDirectoryFiles(SRC_DIR, [".css", ".svelte"]);
  const combinedStyles = styleFiles.map((f) => fs.readFileSync(f, "utf8")).join("\n");
  assert.match(combinedStyles, /#E59A3C/i, "Expected #E59A3C Amber/Copper accent token.");

  const allFrontFiles = walkDirectoryFiles(SRC_DIR, [".css", ".svelte", ".ts"]);
  const saasMatches = [];
  const forbiddenPattern =
    /(#0a84ff|#388bfd|#2563eb|#60a5fa|#1d4ed8|#4c9aff|#6366f1|#8b5cf6|#7c3aed|rgba?\(\s*(?:10[\s,]+132[\s,]+255|56[\s,]+139[\s,]+253|37[\s,]+99[\s,]+235)\b)/i;
  for (const file of allFrontFiles) {
    const content = fs.readFileSync(file, "utf8");
    const hit = content.match(forbiddenPattern);
    if (hit) saasMatches.push(`${toRepoRelative(file)}: ${hit[0]}`);
  }
  assert.deepEqual(saasMatches, [], `Forbidden palette leaks:\n${saasMatches.join("\n")}`);
});

test("T1-R5-05: Build artifacts, cargo check, and pnpm check gates pass cleanly", () => {
  const cargoCheck = spawnSync("cargo", ["check", "--manifest-path", "src-tauri/Cargo.toml"], {
    cwd: REPO_ROOT,
    encoding: "utf8",
  });
  assert.equal(cargoCheck.status, 0, `cargo check failed:\n${cargoCheck.stderr}`);

  const svelteCheck = runPnpmCheckOnce();
  assert.equal(svelteCheck.status, 0, `pnpm check failed:\n${svelteCheck.stdout}\n${svelteCheck.stderr}`);

  const builtIndex = path.join(REPO_ROOT, "build", "index.html");
  assert.ok(fs.existsSync(builtIndex), "Expected compiled SPA at build/index.html.");
});

test("T2-R5-01: Line-count boundary (350 pass vs 351 fail; +page.svelte 300 pass vs 301 fail)", () => {
  const lines350 = Array.from({ length: 350 }, (_, i) => `const x${i} = ${i};`).join("\n");
  const lines351 = Array.from({ length: 351 }, (_, i) => `const x${i} = ${i};`).join("\n");
  const lines300 = Array.from({ length: 300 }, (_, i) => `<!-- ${i} -->`).join("\n");
  const lines301 = Array.from({ length: 301 }, (_, i) => `<!-- ${i} -->`).join("\n");

  assert.equal(isLineCountCompliant(lines350, 350), true);
  assert.equal(isLineCountCompliant(lines351, 350), false);
  assert.equal(isLineCountCompliant(lines300, 300), true);
  assert.equal(isLineCountCompliant(lines301, 300), false);

  const pageLines = countPhysicalLines(fs.readFileSync(path.join(SRC_DIR, "routes", "+page.svelte"), "utf8"));
  assert.ok(pageLines <= 300, `src/routes/+page.svelte has ${pageLines} lines (must be <= 300).`);
});

test("T2-R5-02: Nested forbidden directory names rejected by path scanner & repo walk", () => {
  assert.equal(findForbiddenDirSegment("src/domains/shell/utils/dom.ts"), "utils");
  assert.equal(findForbiddenDirSegment("tests/e2e/helpers/boot.mjs"), "helpers");
  assert.equal(findForbiddenDirSegment("src/domains/settings/misc"), "misc");
  assert.equal(findForbiddenDirSegment("src/domains/overview/common"), "common");
  assert.equal(findForbiddenDirSegment("src/domains/ui/StatusBadge.svelte"), "ui");
  assert.equal(findForbiddenDirSegment("tests/e2e/tauri-runtime/static-spa-server.mjs"), null);
});

test("T2-R5-03: Rust domain modules (media, settings, runner, inventory) obey split & <= 350 lines", () => {
  const requiredDomains = ["media", "settings", "runner", "inventory"];
  for (const domain of requiredDomains) {
    const dir = path.join(RUST_SRC_DIR, domain);
    assert.ok(fs.existsSync(dir), `Missing Rust domain folder: src-tauri/src/${domain}`);
    const rsFiles = walkDirectoryFiles(dir, [".rs"]);
    assert.ok(rsFiles.length > 0, `No .rs files found in src-tauri/src/${domain}`);
    const violations = collectLineViolations(rsFiles, 350);
    assert.deepEqual(violations, [], `Rust split violations in ${domain}: ${violations.join(", ")}`);
  }
});

test("T2-R5-04: tests/e2e/ files themselves obey ELMAS.md (<= 350 lines, domain-named)", () => {
  const e2eFiles = walkDirectoryFiles(E2E_DIR, [".mjs"]);
  assert.ok(e2eFiles.length > 0, "Expected .mjs files under tests/e2e/");
  const violations = collectLineViolations(e2eFiles, 350);
  const segRx = /(?:^|[\\/])(utils|helpers|misc|common|ui)(?:[\\/]|$)/i;
  const baseRx = /^(utils|helpers|misc|common)\./i;
  const badNames = e2eFiles
    .map((f) => toRepoRelative(f))
    .filter((rel) => segRx.test(rel) || baseRx.test(path.basename(rel)));

  assert.deepEqual(violations, [], `tests/e2e/ line violations:\n${violations.join("\n")}`);
  assert.deepEqual(badNames, [], `tests/e2e/ forbidden generic names: ${badNames.join(", ")}`);
});

test("T2-R5-05: svelte-check strict zero-error and zero-warning boundary", () => {
  const result = runPnpmCheckOnce();
  assert.equal(result.status, 0, `pnpm check exited ${result.status}:\n${result.stdout}\n${result.stderr}`);
  const combined = `${result.stdout}\n${result.stderr}`;
  assert.match(combined, /0 errors and 0 warnings/i, `Expected 0 errors and 0 warnings, got:\n${combined}`);
});
