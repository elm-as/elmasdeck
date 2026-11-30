import { spawn, spawnSync } from "node:child_process";
import fs from "node:fs";
import os from "node:os";
import path from "node:path";

const BROWSER_CANDIDATES = [
  process.env.ELMASDECK_E2E_BROWSER,
  "C:\\Program Files (x86)\\Microsoft\\Edge\\Application\\msedge.exe",
  "C:\\Program Files\\Microsoft\\Edge\\Application\\msedge.exe",
  "C:\\Program Files\\Google\\Chrome\\Application\\chrome.exe",
  "C:\\Program Files (x86)\\Google\\Chrome\\Application\\chrome.exe",
].filter(Boolean);

const KEY_CODES = {
  Escape: { key: "Escape", code: "Escape", keyCode: 27 },
  Enter: { key: "Enter", code: "Enter", keyCode: 13 },
  ArrowDown: { key: "ArrowDown", code: "ArrowDown", keyCode: 40 },
  ArrowUp: { key: "ArrowUp", code: "ArrowUp", keyCode: 38 },
  Backspace: { key: "Backspace", code: "Backspace", keyCode: 8 },
  Tab: { key: "Tab", code: "Tab", keyCode: 9 },
};

export function findChromiumExecutable() {
  for (const candidate of BROWSER_CANDIDATES) {
    if (fs.existsSync(candidate)) return candidate;
  }
  throw new Error("No headless Chromium/Edge executable found on host.");
}

function waitForDevToolsEndpoint(proc, timeoutMs) {
  return new Promise((resolve, reject) => {
    let stderr = "";
    const cleanup = () => {
      clearTimeout(timer);
      proc.stderr?.off("data", onData);
      proc.off("exit", onExit);
    };
    const timer = setTimeout(() => {
      cleanup();
      reject(new Error(`Timed out waiting for CDP DevTools URL. stderr=${stderr}`));
    }, timeoutMs);
    const onData = (chunk) => {
      stderr += chunk.toString("utf8");
      const match = stderr.match(/DevTools listening on (ws:\/\/[^\r\n]+)/);
      if (!match) return;
      cleanup();
      resolve(match[1].trim());
    };
    const onExit = (code) => {
      cleanup();
      reject(new Error(`Browser exited prematurely (${code}). stderr=${stderr}`));
    };

    proc.stderr.on("data", onData);
    proc.once("exit", onExit);
  });
}

async function openSocket(wsUrl) {
  const ws = new WebSocket(wsUrl);
  await new Promise((resolve, reject) => {
    ws.addEventListener("open", () => resolve(), { once: true });
    ws.addEventListener("error", (err) => reject(err.error || new Error("WebSocket error")), { once: true });
  });
  return ws;
}

function createCdpRpc(ws) {
  let nextId = 1;
  const pending = new Map();
  const listeners = new Map();

  ws.addEventListener("message", (event) => {
    const msg = JSON.parse(String(event.data));
    if (msg.id && pending.has(msg.id)) {
      const entry = pending.get(msg.id);
      pending.delete(msg.id);
      if (msg.error) entry.reject(new Error(`CDP ${entry.method}: ${msg.error.message}`));
      else entry.resolve(msg.result);
      return;
    }
    if (!msg.method) return;
    const handlers = listeners.get(msg.method) || [];
    for (const handler of handlers) handler(msg.params || {});
  });

  return {
    send(method, params = {}) {
      const id = nextId++;
      return new Promise((resolve, reject) => {
        pending.set(id, { resolve, reject, method });
        ws.send(JSON.stringify({ id, method, params }));
      });
    },
    on(method, handler) {
      const current = listeners.get(method) || [];
      current.push(handler);
      listeners.set(method, current);
    },
  };
}

function killProcessesByUserDataDir(dirPath) {
  if (process.platform !== "win32") return;
  const script = [
    "$target = $env:ELMAS_E2E_CLEANUP_DIR",
    "$procs = @(Get-CimInstance Win32_Process -Filter \"Name='msedge.exe' or Name='chrome.exe'\" -ErrorAction SilentlyContinue | Where-Object { $_.CommandLine -and $_.CommandLine.Contains($target) })",
    "foreach ($p in $procs) { Stop-Process -Id $p.ProcessId -Force -ErrorAction SilentlyContinue }",
    "if ($procs.Count -gt 0) { Wait-Process -Id ($procs.ProcessId) -Timeout 3 -ErrorAction SilentlyContinue }",
  ].join("; ");
  spawnSync("powershell", ["-NoProfile", "-NonInteractive", "-Command", script], {
    env: { ...process.env, ELMAS_E2E_CLEANUP_DIR: dirPath },
    stdio: "ignore",
    timeout: 8000,
    windowsHide: true,
  });
}

async function safeRemoveDir(dirPath) {
  if (!dirPath || !fs.existsSync(dirPath)) return;
  let cleanedByCmdline = false;
  for (let attempt = 0; attempt < 20; attempt++) {
    try {
      fs.rmSync(dirPath, { recursive: true, force: true });
      return;
    } catch {
      if (attempt >= 2 && !cleanedByCmdline) {
        cleanedByCmdline = true;
        killProcessesByUserDataDir(dirPath);
      }
      await new Promise((resolve) => setTimeout(resolve, 200));
    }
  }
}

function killProcessTree(proc) {
  proc.stdin?.destroy();
  proc.stdout?.destroy();
  proc.stderr?.destroy();
  if (!proc.pid) return;
  if (process.platform === "win32") {
    spawnSync("taskkill", ["/F", "/T", "/PID", String(proc.pid)], {
      stdio: "ignore",
      windowsHide: true,
    });
    return;
  }
  if (!proc.killed) proc.kill("SIGKILL");
}

async function closeBrowserResources(ctx) {
  const { proc, pageWs, rpc, userDataDir } = ctx;
  if (process.platform !== "win32" && rpc && pageWs?.readyState === WebSocket.OPEN) {
    await Promise.race([
      rpc.send("Browser.close").catch(() => {}),
      new Promise((resolve) => setTimeout(resolve, 1500)),
    ]);
  }
  try {
    pageWs?.close();
  } catch {
    // Ignore already closed socket during teardown.
  }
  killProcessTree(proc);
  await new Promise((resolve) => setTimeout(resolve, 150));
  await safeRemoveDir(userDataDir);
}

function buildKeyParams(spec) {
  const mapped = KEY_CODES[spec.key];
  if (mapped) {
    return {
      key: mapped.key,
      code: mapped.code,
      windowsVirtualKeyCode: mapped.keyCode,
      modifiers: spec.modifiers || 0,
    };
  }
  const upper = String(spec.key || "").toUpperCase();
  const isDigit = /^[0-9]$/.test(upper);
  return {
    key: spec.key,
    code: spec.code || (isDigit ? `Digit${upper}` : `Key${upper}`),
    windowsVirtualKeyCode: upper.charCodeAt(0),
    modifiers: spec.modifiers || 0,
  };
}

/**
 * Launches headless Edge/Chrome with an isolated user-data-dir and exposes CDP controls.
 */
export async function launchCdpBrowserSession(options = {}) {
  const executable = findChromiumExecutable();
  const userDataDir = fs.mkdtempSync(path.join(os.tmpdir(), "elmasdeck-e2e-"));
  const args = [
    "--headless=new",
    "--disable-gpu",
    "--disable-crash-reporter",
    "--no-first-run",
    "--no-default-browser-check",
    "--disable-extensions",
    "--remote-debugging-port=0",
    "--window-size=1400,900",
    `--user-data-dir=${userDataDir}`,
    "about:blank",
  ];

  const proc = spawn(executable, args, { stdio: ["ignore", "ignore", "pipe"] });
  let pageWs = null;
  let rpc = null;
  try {
    const browserWsUrl = await waitForDevToolsEndpoint(proc, options.timeoutMs || 12000);
    const parsedUrl = new URL(browserWsUrl);
    const targetsRes = await fetch(`http://127.0.0.1:${parsedUrl.port}/json/list`);
    const targets = await targetsRes.json();
    const pageTarget = targets.find((t) => t.type === "page") || targets[0];
    if (!pageTarget?.webSocketDebuggerUrl) {
      throw new Error("No page target available in headless browser.");
    }

    pageWs = await openSocket(pageTarget.webSocketDebuggerUrl);
    rpc = createCdpRpc(pageWs);
    const networkRequests = [];
    const consoleErrors = [];
    const pageExceptions = [];

    rpc.on("Network.requestWillBeSent", (params) => {
      networkRequests.push({ url: params.request?.url || "", type: params.type || "" });
    });
    rpc.on("Runtime.consoleAPICalled", (params) => {
      if (params.type !== "error") return;
      const text = (params.args || []).map((a) => a.value ?? a.description ?? "").join(" ");
      consoleErrors.push(text);
    });
    rpc.on("Runtime.exceptionThrown", (params) => {
      const detail = params.exceptionDetails || {};
      const msg = detail.exception?.description || detail.text || "Uncaught page exception";
      pageExceptions.push(msg);
    });

    await rpc.send("Page.enable");
    await rpc.send("Runtime.enable");
    await rpc.send("Network.enable");

    return createSessionHandle({ proc, pageWs, rpc, userDataDir, networkRequests, consoleErrors, pageExceptions });
  } catch (error) {
    await closeBrowserResources({ proc, pageWs, rpc, userDataDir });
    throw error;
  }
}

function createSessionHandle(ctx) {
  const { proc, pageWs, rpc, userDataDir, networkRequests, consoleErrors, pageExceptions } = ctx;
  let closed = false;

  return {
    networkRequests,
    consoleErrors,
    pageExceptions,

    async addInitScript(source) {
      await rpc.send("Page.addScriptToEvaluateOnNewDocument", { source });
    },

    async navigate(url) {
      await rpc.send("Page.navigate", { url });
      await waitForDocumentReady(rpc);
    },

    async reload() {
      await rpc.send("Page.reload", { ignoreCache: true });
      await waitForDocumentReady(rpc);
    },

    async setViewport(width, height) {
      await rpc.send("Emulation.setDeviceMetricsOverride", {
        width,
        height,
        deviceScaleFactor: 1,
        mobile: false,
      });
      await new Promise((resolve) => setTimeout(resolve, 100));
    },

    async evaluate(expression) {
      const result = await rpc.send("Runtime.evaluate", {
        expression,
        awaitPromise: true,
        returnByValue: true,
      });
      if (result.exceptionDetails) {
        const msg = result.exceptionDetails.exception?.description || result.exceptionDetails.text;
        throw new Error(`Runtime.evaluate failed: ${msg}`);
      }
      return result.result?.value;
    },

    async dispatchShortcut(spec) {
      const modifiers = (spec.ctrlKey ? 2 : 0) | (spec.altKey ? 1 : 0) | (spec.shiftKey ? 8 : 0);
      const base = buildKeyParams({ ...spec, modifiers });
      await rpc.send("Input.dispatchKeyEvent", { type: "rawKeyDown", ...base });
      await rpc.send("Input.dispatchKeyEvent", { type: "keyUp", ...base });
    },

    async typeText(text) {
      await rpc.send("Input.insertText", { text });
    },

    async close() {
      if (closed) return;
      closed = true;
      await closeBrowserResources({ proc, pageWs, rpc, userDataDir });
    },
  };
}

async function waitForDocumentReady(rpc) {
  for (let i = 0; i < 100; i++) {
    const res = await rpc.send("Runtime.evaluate", {
      expression: "document.readyState",
      returnByValue: true,
    });
    if (res.result?.value === "complete") {
      await new Promise((resolve) => setTimeout(resolve, 120));
      return;
    }
    await new Promise((resolve) => setTimeout(resolve, 40));
  }
  throw new Error("Timed out waiting for document.readyState === complete.");
}
