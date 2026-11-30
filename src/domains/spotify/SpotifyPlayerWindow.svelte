<script lang="ts">
  import type { AudioLevels } from "../media/audio-levels-session.svelte";
  import AppIcon from "../shell/AppIcon.svelte";
  import FloatingPanel from "../shell/FloatingPanel.svelte";
  import SpotifyConnectForm from "./SpotifyConnectForm.svelte";
  import SpotifyLibrary from "./SpotifyLibrary.svelte";
  import SpotifyTransport from "./SpotifyTransport.svelte";
  import type { SpotifySession } from "./spotify-session.svelte";
  import type { SpotifyLibraryTab } from "./spotify-types";

  interface Props {
    session: SpotifySession;
    audioLevels: AudioLevels;
    hasAudioSignal: boolean;
    docked: boolean;
    onClose: () => void;
    onOpenExternal: (url: string) => void;
  }

  let { session, audioLevels, hasAudioSignal, docked, onClose, onOpenExternal }: Props = $props();

  let tab = $state<SpotifyLibraryTab>("playlists");
</script>

<FloatingPanel
  title="Spotify"
  accent="#1db954"
  defaultWidth={380}
  defaultHeight={600}
  minWidth={320}
  minHeight={420}
  {docked}
  {onClose}
>
  {#snippet actions()}
    <button type="button" class="icon-btn" title="Ouvrir Spotify Web" aria-label="Ouvrir Spotify Web" onclick={() => onOpenExternal("https://open.spotify.com")}>
      <AppIcon name="external-link" size={14} />
    </button>
  {/snippet}

  {#if !session.isConnected}
    <SpotifyConnectForm {session} />
  {:else}
    <SpotifyTransport {session} {audioLevels} {hasAudioSignal} onShowDevices={() => (tab = "devices")} />
    <SpotifyLibrary {session} {tab} onTabChange={(next) => (tab = next)} />
  {/if}
</FloatingPanel>
