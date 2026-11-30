import fs from "node:fs";
import http from "node:http";
import path from "node:path";

const MIME_TYPES = {
  ".html": "text/html; charset=utf-8",
  ".js": "application/javascript; charset=utf-8",
  ".mjs": "application/javascript; charset=utf-8",
  ".css": "text/css; charset=utf-8",
  ".json": "application/json; charset=utf-8",
  ".woff2": "font/woff2",
  ".woff": "font/woff",
  ".ttf": "font/ttf",
  ".svg": "image/svg+xml",
  ".png": "image/png",
  ".jpg": "image/jpeg",
  ".webp": "image/webp",
  ".ico": "image/x-icon",
};

function resolveAssetPath(rootDir, requestUrl) {
  const cleanUrl = (requestUrl || "/").split("?")[0].split("#")[0];
  const decoded = decodeURIComponent(cleanUrl);
  const relative = decoded === "/" ? "index.html" : decoded.replace(/^\/+/, "");
  const resolved = path.resolve(rootDir, relative);
  if (!resolved.startsWith(rootDir)) {
    return path.join(rootDir, "index.html");
  }
  if (fs.existsSync(resolved) && fs.statSync(resolved).isFile()) {
    return resolved;
  }
  return path.join(rootDir, "index.html");
}

function sendFileResponse(res, filePath) {
  const ext = path.extname(filePath).toLowerCase();
  const contentType = MIME_TYPES[ext] || "application/octet-stream";
  const body = fs.readFileSync(filePath);
  res.writeHead(200, {
    "Content-Type": contentType,
    "Content-Length": body.length,
    "Cache-Control": "no-store",
  });
  res.end(body);
}

/**
 * Starts an ephemeral 127.0.0.1 HTTP server serving the compiled Svelte SPA (`build/`).
 */
export async function startStaticSpaServer(buildDir) {
  const rootDir = path.resolve(buildDir);
  const indexPath = path.join(rootDir, "index.html");
  if (!fs.existsSync(indexPath)) {
    throw new Error(`Missing compiled SPA entrypoint: ${indexPath}`);
  }

  const server = http.createServer((req, res) => {
    try {
      const target = resolveAssetPath(rootDir, req.url);
      sendFileResponse(res, target);
    } catch (error) {
      res.writeHead(500, { "Content-Type": "text/plain; charset=utf-8" });
      res.end(String(error));
    }
  });

  await new Promise((resolve, reject) => {
    server.once("error", reject);
    server.listen(0, "127.0.0.1", resolve);
  });

  const address = server.address();
  const port = typeof address === "object" && address ? address.port : 0;
  return {
    baseUrl: `http://127.0.0.1:${port}`,
    async close() {
      server.closeAllConnections?.();
      await new Promise((resolve) => server.close(() => resolve()));
    },
  };
}
