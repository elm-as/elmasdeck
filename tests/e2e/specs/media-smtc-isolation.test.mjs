import assert from "node:assert/strict";
import test from "node:test";
import {
  EMPTY_NOW_PLAYING,
  SPOTIFY_NOW_PLAYING,
  createBaseMockState,
} from "../fixtures/domain-telemetry-fixtures.mjs";
import { openMockedSpaSession } from "../tauri-runtime/spa-test-harness.mjs";
import {
  assertNoBrowserErrors,
  getBodyText,
  setMockState,
  waitForCondition,
} from "../tauri-runtime/spa-ui-driver.mjs";

test("T1-R1-06: NowPlayingCard & FloatingSpotifyBubble show Spotify track and ignore YouTube-filtered empty SMTC", async () => {
  const app = await openMockedSpaSession(createBaseMockState({ nowPlaying: EMPTY_NOW_PLAYING }));
  try {
    const initialCard = await app.session.evaluate(`document.querySelector(".now-card")?.innerText || ""`);
    const initialBubble = await app.session.evaluate(`document.querySelector(".bubble")?.innerText || ""`);
    assert.match(initialCard, /Aucune lecture/i);
    assert.match(initialBubble, /Spotify/i);

    await setMockState(app.session, { nowPlaying: SPOTIFY_NOW_PLAYING });
    await waitForCondition(app.session, `document.body.innerText.includes("Midnight City")`, 5000);

    const updatedText = await getBodyText(app.session);
    assert.match(updatedText, /Midnight City/);
    assert.match(updatedText, /M83/);
    await assertNoBrowserErrors(app.session);
  } finally {
    await app.close();
  }
});
