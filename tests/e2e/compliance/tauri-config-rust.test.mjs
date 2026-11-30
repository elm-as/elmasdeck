import assert from "node:assert/strict";
import { spawnSync } from "node:child_process";
import fs from "node:fs";
import path from "node:path";
import test from "node:test";
import { REPO_ROOT } from "./source-tree-scanner.mjs";

const TAURI_DIR = path.join(REPO_ROOT, "src-tauri");

let cachedCargoTest = null;
function runCargoTestOnce() {
  if (cachedCargoTest) return cachedCargoTest;
  cachedCargoTest = spawnSync(
    "cargo",
    ["test", "--manifest-path", path.join(TAURI_DIR, "Cargo.toml")],
    { cwd: REPO_ROOT, encoding: "utf8" },
  );
  return cachedCargoTest;
}

function assertCargoModuleTestsPassed(modulePattern, label) {
  const result = runCargoTestOnce();
  assert.equal(result.status, 0, `cargo test failed:\n${result.stdout}\n${result.stderr}`);
  const lines = result.stdout.split(/\r?\n/);
  const matched = lines.filter((line) => modulePattern.test(line) && /\.\.\.\s+ok\s*$/.test(line));
  assert.ok(matched.length > 0, `Expected passing cargo tests for ${label}, stdout:\n${result.stdout}`);
}

function readRustFile(relativePath) {
  const fullPath = path.join(TAURI_DIR, "src", relativePath);
  assert.ok(fs.existsSync(fullPath), `Missing Rust source file: src-tauri/src/${relativePath}`);
  return fs.readFileSync(fullPath, "utf8");
}

test("T1-R1-01: SMTC uses $mgr.GetSessions() and selects desktop Spotify from multi-session list", () => {
  const mediaMod = readRustFile("media/mod.rs");
  assert.match(mediaMod, /\$mgr\.GetSessions\(\)/, "Expected $mgr.GetSessions() in media/mod.rs");
  assert.doesNotMatch(mediaMod, /GetCurrentSession\(\)/, "Unfiltered GetCurrentSession() must be removed");
  assertCargoModuleTestsPassed(/media::.*tests::.*(?:array|spotify|desktop|multi)/i, "desktop Spotify multi-session");
});

test("T1-R1-02: SMTC recognizes Microsoft Store Spotify AUMID", () => {
  const selector = readRustFile("media/smtc_selector.rs");
  assert.match(selector, /SpotifyAB\.SpotifyMusic/i, "Expected Store Spotify AUMID test coverage");
  assertCargoModuleTestsPassed(/media::.*recognizes_spotify_sources/, "Store Spotify AUMID");
});

test("T1-R1-03: SMTC excludes Chrome/Edge/Firefox YouTube sessions when Spotify absent", () => {
  const selector = readRustFile("media/smtc_selector.rs");
  assert.match(selector, /chrome\.exe/i);
  assert.match(selector, /msedge\.exe/i);
  assertCargoModuleTestsPassed(/media::.*ignores_non_spotify_sessions/, "exclude browsers");
});

test("T1-R1-04: SMTC prefers Playing Spotify over Paused Spotify session", () => {
  assertCargoModuleTestsPassed(/media::.*prefers_playing_spotify_over_paused/, "Playing over Paused");
});

test("T1-R1-05: send_media_command targets Spotify SMTC session and accepts play_pause/next/previous", () => {
  const mediaMod = readRustFile("media/mod.rs");
  assert.match(mediaMod, /SMTC_COMMAND_TEMPLATE/);
  assert.match(mediaMod, /Where-Object\s*\{\s*\$_\.SourceAppUserModelId\s*-match/);
  assert.match(mediaMod, /TryTogglePlayPauseAsync|__METHOD__/);
  assertCargoModuleTestsPassed(/media::.*resolves_winrt_methods/, "WinRT media methods");
});

test("T1-R2-01: Borderless Win11 config, laptop-DPI window bounds, capabilities, and registered commands", () => {
  const conf = JSON.parse(fs.readFileSync(path.join(TAURI_DIR, "tauri.conf.json"), "utf8"));
  const win = conf.app?.windows?.[0];
  assert.ok(win, "Expected windows[0] in tauri.conf.json");
  assert.equal(win.decorations, false, "Expected decorations: false in tauri.conf.json");
  assert.ok(win.width <= 1280, `Expected laptop-friendly width <= 1280, got ${win.width}`);
  assert.ok(win.height <= 780, `Expected laptop-friendly height <= 780, got ${win.height}`);
  assert.ok(win.minWidth <= 900, `Expected laptop-friendly minWidth <= 900, got ${win.minWidth}`);
  assert.ok(win.minHeight <= 620, `Expected laptop-friendly minHeight <= 620, got ${win.minHeight}`);

  const cap = JSON.parse(fs.readFileSync(path.join(TAURI_DIR, "capabilities", "default.json"), "utf8"));
  const requiredPerms = [
    "core:window:allow-minimize",
    "core:window:allow-maximize",
    "core:window:allow-unmaximize",
    "core:window:allow-toggle-maximize",
    "core:window:allow-close",
    "core:window:allow-start-dragging",
    "core:window:allow-is-maximized",
  ];
  for (const perm of requiredPerms) {
    assert.ok(cap.permissions?.includes(perm), `Missing capability permission: ${perm}`);
  }

  const libRs = readRustFile("lib.rs");
  for (const cmd of ["load_app_settings", "save_app_settings", "pick_workspace_folder", "detect_installed_ides"]) {
    assert.ok(libRs.includes(cmd), `Command not registered in lib.rs: ${cmd}`);
  }
});

test("T1-R2-07: Rust load_app_settings & save_app_settings camelCase roundtrip tests pass", () => {
  const settingsMod = readRustFile("settings/mod.rs");
  assert.match(settingsMod, /rename_all\s*=\s*"camelCase"/);
  assertCargoModuleTestsPassed(/settings::tests::save_and_load_round_trip/, "settings roundtrip");
  assertCargoModuleTestsPassed(/settings::tests::settings_json_uses_camel_case/, "settings camelCase");
});

test("T1-R4-02: Rust resolve_workspace_root rejects None without personal path fallback", () => {
  const scanner = readRustFile("inventory/scanner.rs");
  assert.doesNotMatch(scanner, /C:\\Users\\elmas/i, "Personal path fallback must be removed from scanner.rs");
  assertCargoModuleTestsPassed(/inventory::scanner::tests::rejects_none/, "scanner None rejection");
});

test("T2-R1-01: Case-insensitive SPOTIFY / com.spotify.client AUMID matching", () => {
  const selector = readRustFile("media/smtc_selector.rs");
  assert.match(selector, /to_ascii_lowercase\(\)\.contains\("spotify"\)/);
  assertCargoModuleTestsPassed(/media::.*recognizes_spotify_sources/, "case-insensitive Spotify AUMID");
});

test("T2-R1-02: Spotify Paused + Chrome YouTube Playing stays Spotify Paused", () => {
  assertCargoModuleTestsPassed(/media::.*keeps_paused_spotify_when_chrome_youtube_is_playing/, "Paused Spotify isolation");
});

test("T2-R1-03: Malformed, empty, or whitespace-title SMTC JSON handled gracefully", () => {
  assertCargoModuleTestsPassed(/media::.*parses_empty_single_array_and_invalid_json/, "malformed SMTC JSON");
  assertCargoModuleTestsPassed(/media::.*ignores_spotify_sessions_with_empty_titles/, "whitespace SMTC title");
});

test("T2-R1-04: Non-data:image thumbnails filtered out while preserving track metadata", () => {
  assertCargoModuleTestsPassed(/media::.*filters_invalid_thumbnails/, "invalid thumbnail filtering");
});

test("T2-R1-05: Unknown send_media_command action returns structured Err", () => {
  const selector = readRustFile("media/smtc_selector.rs");
  assert.match(selector, /resolve_winrt_media_method\("stop"\)\.is_err\(\)/);
  assertCargoModuleTestsPassed(/media::.*resolves_winrt_methods/, "unknown media command Err");
});

test("T2-R2-03: Whitespace or nonexistent workspace root rejected cleanly in Rust scanner", () => {
  assertCargoModuleTestsPassed(/inventory::scanner::tests::rejects_missing_directory/, "missing root error");
  assertCargoModuleTestsPassed(/inventory::scanner::tests::rejects_none_and_whitespace/, "whitespace root error");
});

test("T2-R4-04: detect_installed_ides handles 0 installed IDEs and partial IDEs cleanly", () => {
  const ideDetector = readRustFile("runner/ide_detector.rs");
  assert.match(ideDetector, /detect_ides_with_env/);
  assertCargoModuleTestsPassed(/runner::ide_detector::tests::returns_unavailable_when_no_candidate_exists/, "0 IDEs");
  assertCargoModuleTestsPassed(/runner::ide_detector::tests::detects_ide_from_mock_path_dir/, "partial IDEs");
});
