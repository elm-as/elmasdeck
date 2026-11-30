import { spawnSync } from "node:child_process";
import fs from "node:fs";
import path from "node:path";

const REPO_ROOT = process.cwd();
const E2E_ROOT = path.join(REPO_ROOT, "tests", "e2e");

function collectTestFiles(dirName) {
  const targetDir = path.join(E2E_ROOT, dirName);
  if (!fs.existsSync(targetDir)) return [];
  return fs
    .readdirSync(targetDir, { withFileTypes: true })
    .filter((entry) => entry.isFile() && entry.name.endsWith(".test.mjs"))
    .map((entry) => path.join("tests", "e2e", dirName, entry.name))
    .sort();
}

function runPreflightBuildIfRequested(args) {
  if (!args.includes("--build")) return 0;
  console.log("[e2e] Running pre-flight pnpm build...");
  const result = spawnSync("pnpm", ["build"], {
    cwd: REPO_ROOT,
    shell: process.platform === "win32",
    stdio: "inherit",
  });
  return result.status ?? 1;
}

function main() {
  const args = process.argv.slice(2);
  const buildStatus = runPreflightBuildIfRequested(args);
  if (buildStatus !== 0) process.exit(buildStatus);

  const testFiles = [
    ...collectTestFiles("compliance"),
    ...collectTestFiles("specs"),
  ];
  if (testFiles.length === 0) {
    console.error("[e2e] No *.test.mjs files found under tests/e2e/compliance or tests/e2e/specs.");
    process.exit(1);
  }

  console.log(`[e2e] Executing ${testFiles.length} test suites sequentially (--test-concurrency=1)...`);
  const result = spawnSync(
    process.execPath,
    ["--test", "--test-reporter=spec", "--test-concurrency=1", ...testFiles],
    { cwd: REPO_ROOT, stdio: "inherit" },
  );
  process.exit(result.status ?? 1);
}

main();
