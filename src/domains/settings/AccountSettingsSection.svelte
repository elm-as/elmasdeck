<script lang="ts">
  import CloudKeysDrawer from "../cloud/CloudKeysDrawer.svelte";
  import { PROVIDER_META } from "../cloud/cloud-service";
  import type { CloudProviderId, ProviderConnection } from "../cloud/cloud-types";
  import type { NetlifyAccountStatus } from "../netlify/netlify-types";
  import AppIcon from "../shell/AppIcon.svelte";
  import SpotifyConnectForm from "../spotify/SpotifyConnectForm.svelte";
  import type { SpotifySession } from "../spotify/spotify-session.svelte";

  const FALLBACK_CLOUD_PROVIDERS: ProviderConnection[] = (
    Object.keys(PROVIDER_META) as CloudProviderId[]
  ).map((provider) => ({
    provider,
    configured: false,
    count: 0,
    error: null,
  }));

  interface Props {
    netlifyAccount?: NetlifyAccountStatus | null;
    cloudProviders?: readonly ProviderConnection[];
    spotifySession?: SpotifySession | null;
    onRefreshNetlify?: () => void;
    onRefreshCloud?: () => void;
    onOpenCloudKeys?: () => void;
  }

  let {
    netlifyAccount = null,
    cloudProviders = [],
    spotifySession = null,
    onRefreshNetlify,
    onRefreshCloud,
    onOpenCloudKeys,
  }: Props = $props();

  let feedback = $state<string | null>(null);
  let feedbackError = $state<string | null>(null);

  let effectiveCloudProviders = $derived(
    cloudProviders.length > 0 ? cloudProviders : FALLBACK_CLOUD_PROVIDERS,
  );

  let configuredCloudCount = $derived(
    effectiveCloudProviders.filter((provider) => provider.configured).length,
  );

  function handleCloudSaved(message: string) {
    feedbackError = null;
    feedback = message;
    onRefreshCloud?.();
  }

  function handleCloudError(message: string) {
    feedback = null;
    feedbackError = message;
  }
</script>

<section class="settings-section" aria-labelledby="accounts-section-title">
  <div class="section-head">
    <div>
      <h3 id="accounts-section-title">Comptes & Clés API</h3>
      <p class="section-desc">État des connexions Netlify, fournisseurs Cloud et Spotify.</p>
    </div>
  </div>

  <div class="account-card">
    <div class="card-row">
      <div class="account-id">
        <AppIcon name="netlify" size={15} />
        <div>
          <div class="account-title">Netlify CLI / Token</div>
          <div class="account-sub">
            {#if netlifyAccount?.authenticated}
              <span class="status-dot dot-ok"></span>
              <span>{netlifyAccount.userName ?? netlifyAccount.email}</span>
              <span class="tabular muted">({netlifyAccount.source})</span>
            {:else}
              <span class="status-dot dot-warn"></span>
              <span>Hors ligne — exécutez <code class="tabular">netlify login</code> ou définissez <code class="tabular">NETLIFY_AUTH_TOKEN</code></span>
            {/if}
          </div>
        </div>
      </div>
      {#if onRefreshNetlify}
        <button type="button" class="btn" onclick={onRefreshNetlify}>
          <AppIcon name="refresh" size={13} />
          <span>Vérifier</span>
        </button>
      {/if}
    </div>
  </div>

  <div class="account-card">
    <div class="card-row">
      <div class="account-id">
        <AppIcon name="cloud" size={15} />
        <div>
          <div class="account-title">Clés API Cloud</div>
          <div class="account-sub tabular">
            {configuredCloudCount} / 4 fournisseur(s) configuré(s)
          </div>
        </div>
      </div>
      {#if onOpenCloudKeys}
        <button type="button" class="btn" onclick={onOpenCloudKeys}>
          <AppIcon name="settings" size={13} />
          <span>Ouvrir Cloud</span>
        </button>
      {/if}
    </div>

    {#if feedback}
      <p class="msg-ok">{feedback}</p>
    {/if}
    {#if feedbackError}
      <p class="msg-err">{feedbackError}</p>
    {/if}

    <div class="cloud-keys-host">
      <CloudKeysDrawer
        providers={effectiveCloudProviders}
        onSaved={handleCloudSaved}
        onError={handleCloudError}
      />
    </div>
  </div>

  <div class="account-card">
    <div class="card-row">
      <div class="account-id">
        <AppIcon name="spotify" size={15} />
        <div>
          <div class="account-title">Spotify Web API</div>
          <div class="account-sub">
            {#if spotifySession?.isConnected}
              <span class="status-dot dot-ok"></span>
              <span>Connecté (OAuth PKCE actif)</span>
            {:else if spotifySession?.status?.clientIdSaved}
              <span class="status-dot dot-warn"></span>
              <span>Client ID enregistré — connexion requise</span>
            {:else}
              <span class="status-dot dot-idle"></span>
              <span>Non connecté</span>
            {/if}
          </div>
        </div>
      </div>
      {#if spotifySession?.isConnected}
        <button type="button" class="btn btn-danger" onclick={() => void spotifySession.disconnect()}>
          Déconnecter
        </button>
      {/if}
    </div>

    {#if spotifySession && !spotifySession.isConnected}
      <div class="spotify-host">
        <SpotifyConnectForm session={spotifySession} />
      </div>
    {:else if !spotifySession}
      <p class="muted-note">Ouvrez le panneau Spotify pour configurer la connexion OAuth.</p>
    {/if}
  </div>
</section>

<style>
  .settings-section { display: flex; flex-direction: column; gap: 10px; }
  .section-head h3 { margin: 0; font-size: 13.5px; font-weight: 600; color: var(--text-primary); }
  .section-desc { margin: 2px 0 0; font-size: 12px; color: var(--text-muted); }
  .account-card { padding: 11px 12px; border-radius: var(--radius-md); background: var(--bg-input); border: 1px solid var(--border-hairline); display: flex; flex-direction: column; gap: 10px; }
  .card-row { display: flex; align-items: center; justify-content: space-between; gap: 10px; }
  .account-id { display: flex; align-items: flex-start; gap: 10px; min-width: 0; color: var(--accent-text); }
  .account-title { font-size: 12.5px; font-weight: 600; color: var(--text-primary); }
  .account-sub { display: flex; align-items: center; flex-wrap: wrap; gap: 6px; font-size: 11.5px; color: var(--text-secondary); margin-top: 2px; }
  .muted { color: var(--text-muted); }
  .muted-note { margin: 0; font-size: 11.5px; color: var(--text-muted); }
  .msg-ok { margin: 0; font-size: 11.5px; color: var(--status-ok-text); }
  .msg-err { margin: 0; font-size: 11.5px; color: var(--status-err-text); }
  .cloud-keys-host :global(.keys-drawer) { padding: 10px; grid-template-columns: 1fr; border-radius: var(--radius-sm); border: 1px solid var(--border-hairline); }
  .spotify-host :global(.connect) { padding: 10px; border-radius: var(--radius-sm); border: 1px solid var(--border-hairline); background: var(--bg-subtle); }
  .account-card :global(svg) { pointer-events: none; }
</style>
