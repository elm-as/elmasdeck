import fs from "node:fs";
import path from "node:path";

export const REPO_ROOT = process.cwd();
export const FORBIDDEN_DIR_NAMES = new Set(["utils", "helpers", "misc", "common", "ui"]);

/**
 * Counts physical lines identically to editors and `wc -l` (preserving blank lines).
 */
export function countPhysicalLines(text) {
  if (text.length === 0) return 0;
  return text.replace(/\r?\n$/, "").split(/\r?\n/).length;
}

/**
 * Checks whether a single file line count passes the configured maximum cap.
 */
export function isLineCountCompliant(text, maxLines) {
  return countPhysicalLines(text) <= maxLines;
}

/**
 * Detects any forbidden catch-all directory segment in a relative or absolute path.
 */
export function findForbiddenDirSegment(targetPath) {
  const segments = targetPath.split(/[\\/]+/).filter(Boolean);
  for (const seg of segments) {
    if (FORBIDDEN_DIR_NAMES.has(seg.toLowerCase())) return seg;
  }
  return null;
}

export function walkDirectoryFiles(rootDir, extensions) {
  if (!fs.existsSync(rootDir)) return [];
  const results = [];
  const stack = [rootDir];

  while (stack.length > 0) {
    const current = stack.pop();
    const entries = fs.readdirSync(current, { withFileTypes: true });
    for (const entry of entries) {
      if (entry.isDirectory() && (entry.name === "target" || entry.name === "node_modules")) continue;
      const fullPath = path.join(current, entry.name);
      if (entry.isDirectory()) {
        stack.push(fullPath);
        continue;
      }
      if (!extensions || extensions.some((ext) => entry.name.endsWith(ext))) {
        results.push(fullPath);
      }
    }
  }
  return results.sort();
}

export function walkSubdirectories(rootDir) {
  if (!fs.existsSync(rootDir)) return [];
  const dirs = [];
  const stack = [rootDir];

  while (stack.length > 0) {
    const current = stack.pop();
    const entries = fs.readdirSync(current, { withFileTypes: true });
    for (const entry of entries) {
      if (!entry.isDirectory()) continue;
      if (entry.name === "target" || entry.name === "node_modules") continue;
      const fullPath = path.join(current, entry.name);
      dirs.push(fullPath);
      stack.push(fullPath);
    }
  }
  return dirs.sort();
}

export function toRepoRelative(filePath) {
  return path.relative(REPO_ROOT, filePath).replace(/\\/g, "/");
}
