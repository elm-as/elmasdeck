import path from "node:path";
import { launchCdpBrowserSession } from "./cdp-browser-session.mjs";
import { startStaticSpaServer } from "./static-spa-server.mjs";
import { buildTauriInitScript } from "./tauri-internals-mock.mjs";

const BUILD_DIR = path.resolve(process.cwd(), "build");

/**
 * Boots the compiled SPA over HTTP, injects Tauri IPC mocks, and attaches a CDP browser session.
 */
export async function openMockedSpaSession(initialState, options = {}) {
  const server = await startStaticSpaServer(options.buildDir || BUILD_DIR);
  let session = null;

  try {
    session = await launchCdpBrowserSession({ timeoutMs: options.timeoutMs || 12000 });
    await session.addInitScript(buildTauriInitScript(initialState));
    await session.navigate(`${server.baseUrl}/`);
    await waitForAppMounted(session);
  } catch (error) {
    if (session) await session.close();
    await server.close();
    throw error;
  }

  return {
    session,
    server,
    async close() {
      try {
        await session.close();
      } finally {
        await server.close();
      }
    },
  };
}

async function waitForAppMounted(session) {
  for (let i = 0; i < 240; i++) {
    const mounted = await session.evaluate(
      "Boolean(document.querySelector('.app-shell, [role=\"dialog\"], main'))",
    );
    if (mounted) {
      await new Promise((resolve) => setTimeout(resolve, 180));
      return;
    }
    await new Promise((resolve) => setTimeout(resolve, 50));
  }
  throw new Error("Timed out waiting for ElmasDeck SPA root to mount.");
}
