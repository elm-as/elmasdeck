<script lang="ts">
  import type { SpotifySession } from "./spotify-session.svelte";

  interface Props {
    session: SpotifySession;
  }

  let { session }: Props = $props();

  let clientId = $state("");
  let copied = $state(false);
  let redirectUri = $derived(session.status?.redirectUri ?? "http://127.0.0.1:47821/callback");

  async function handleCopy() {
    await navigator.clipboard.writeText(redirectUri);
    copied = true;
    setTimeout(() => (copied = false), 1500);
  }

  function handleSubmit(event: Event) {
    event.preventDefault();
    void session.connect(clientId);
  }
</script>

<form class="connect" onsubmit={handleSubmit}>
  <h3>Connecter Spotify</h3>
  <ol>
    <li>Crée une app sur developer.spotify.com/dashboard (API : Web API).</li>
    <li>
      Ajoute cette Redirect URI :
      <button type="button" class="uri tabular" onclick={() => void handleCopy()}>
        {copied ? "Copiée" : redirectUri}
      </button>
    </li>
    <li>Colle le Client ID ci-dessous.</li>
  </ol>

  <input
    class="search-field client-id tabular"
    type="text"
    bind:value={clientId}
    placeholder="Client ID"
    autocomplete="off"
  />
  <button type="submit" class="btn btn-accent" disabled={session.isConnecting || !clientId.trim()}>
    {session.isConnecting ? "Valide dans le navigateur…" : "Connecter"}
  </button>

  {#if session.error}
    <p class="error">{session.error}</p>
  {/if}
</form>

<style>
  .connect {
    padding: 18px;
    display: flex;
    flex-direction: column;
    gap: 12px;
  }

  h3 {
    margin: 0;
    font-size: 15px;
  }

  ol {
    margin: 0;
    padding-left: 18px;
    display: flex;
    flex-direction: column;
    gap: 6px;
    color: var(--text-secondary);
    font-size: 12px;
  }

  .uri {
    margin-top: 4px;
    display: block;
    padding: 4px 8px;
    border-radius: 6px;
    border: 1px solid var(--border-hairline);
    background: var(--bg-input);
    color: var(--accent-text);
    font-size: 11.5px;
    cursor: copy;
  }

  .client-id {
    width: 100%;
  }

  .error {
    margin: 0;
    color: var(--status-err-text);
    font-size: 12px;
  }
</style>
