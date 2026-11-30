<script lang="ts">
  import FloatingWebAppWindow from "../embedded-view/FloatingWebAppWindow.svelte";
  import type { AudioLevels } from "../media/audio-levels-session.svelte";
  import type { EnabledModulesDto } from "../settings/settings-types";
  import type { SpotifySession } from "../spotify/spotify-session.svelte";
  import SpotifyPlayerWindow from "../spotify/SpotifyPlayerWindow.svelte";
  import type { SideAppId } from "./navigation-types";

  const DISCORD_URL = "https://discord.com/app";
  const DISCORD_MIN_CSS_WIDTH = 960;

  interface Props {
    activeSideApp: SideAppId | null;
    enabledModules: EnabledModulesDto;
    spotify: SpotifySession;
    audioLevels: AudioLevels;
    hasAudioSignal: boolean;
    docked: boolean;
    suspended?: boolean;
    onCloseSpotify: () => void;
    onCloseDiscord: () => void;
    onOpenUrl: (url: string) => void;
  }

  let {
    activeSideApp,
    enabledModules,
    spotify,
    audioLevels,
    hasAudioSignal,
    docked,
    suspended = false,
    onCloseSpotify,
    onCloseDiscord,
    onOpenUrl,
  }: Props = $props();
</script>

{#if activeSideApp === "spotify" && enabledModules.spotify}
  <SpotifyPlayerWindow
    session={spotify}
    {audioLevels}
    {hasAudioSignal}
    {docked}
    onClose={onCloseSpotify}
    onOpenExternal={onOpenUrl}
  />
{:else if activeSideApp === "discord" && enabledModules.discord}
  <FloatingWebAppWindow
    viewId="app-discord"
    title="Discord"
    url={DISCORD_URL}
    accent="#5865f2"
    minCssWidth={DISCORD_MIN_CSS_WIDTH}
    {docked}
    {suspended}
    onClose={onCloseDiscord}
    onOpenExternal={onOpenUrl}
  />
{/if}
