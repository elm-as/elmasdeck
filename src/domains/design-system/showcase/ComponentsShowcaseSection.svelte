<script lang="ts">
  import AppIcon from "../../shell/AppIcon.svelte";
  import Badge from "../Badge.svelte";
  import DataTable from "../DataTable.svelte";
  import Drawer from "../Drawer.svelte";
  import EmptyState from "../EmptyState.svelte";
  import Skeleton from "../Skeleton.svelte";
  import {
    DEMO_ORDERS,
    DEMO_ORDER_COLUMNS,
    ORDER_STATUS_FILTERS,
    type DemoOrderRow,
  } from "../design-demo-data";
  import { formatAbidjanDate, formatFcfa, maskSensitiveValue } from "../formatters";
  import type { ToastController } from "../toast-store.svelte";

  interface Props {
    toasts: ToastController;
    loading: boolean;
    onOpenPalette: () => void;
  }

  let { toasts, loading, onOpenPalette }: Props = $props();

  let selectedOrder = $state<DemoOrderRow | null>(null);
  let phoneRevealed = $state(false);

  function openOrderDrawer(row: DemoOrderRow): void {
    selectedOrder = row;
    phoneRevealed = false;
  }

  function revealPhone(): void {
    if (!selectedOrder) return;
    phoneRevealed = true;
    toasts.push({
      tone: "warn",
      title: "Numéro révélé (audit simulé)",
      description: `Consultation du contact de ${selectedOrder.buyerName} sur ${selectedOrder.id}.`,
    });
  }
</script>

<section id="composants" class="showcase-section">
  <header class="section-head">
    <div>
      <h2 class="section-title">3. Tableaux, Drawer, États & Overlays</h2>
      <p class="section-desc">
        Lignes 44 px, tri accessible, export CSV, panneau latéral natif, Skeleton, EmptyState et Toasts.
      </p>
    </div>
  </header>

  <DataTable
    caption="Commandes DaloaMarket de démonstration"
    rows={DEMO_ORDERS}
    columns={DEMO_ORDER_COLUMNS}
    getRowId={(row) => row.id}
    selectedId={selectedOrder?.id ?? null}
    searchPlaceholder="Filtrer par ID, acheteur ou quartier…"
    statusOptions={ORDER_STATUS_FILTERS}
    getStatus={(row) => row.status}
    exportFilename="daloamarket-commandes-demo.csv"
    {loading}
    onRowSelect={openOrderDrawer}
  />

  <div class="ds-grid">
    <article class="ds-card ds-col-4 state-card">
      <h3 class="card-heading">Badges & statuts</h3>
      <div class="badge-cluster">
        <Badge tone="neutral" dot>Neutre</Badge>
        <Badge tone="accent" dot>En livraison</Badge>
        <Badge tone="ok" dot>Livrée</Badge>
        <Badge tone="warn" dot>Escrow financé</Badge>
        <Badge tone="danger" dot>Litige ouvert</Badge>
        <Badge tone="neutral" mono size="sm">PORT :1420</Badge>
      </div>
      <div class="overlay-btns">
        <button type="button" class="ds-btn ds-btn-primary ds-btn-sm" onclick={onOpenPalette}>
          <AppIcon name="command" size={14} />
          <span>Ouvrir Palette (Ctrl+K)</span>
        </button>
        <button
          type="button"
          class="ds-btn ds-btn-subtle ds-btn-sm"
          onclick={() =>
            toasts.push({
              tone: "ok",
              title: "Source DaloaMarket synchronisée",
              description: "Cache Rust mis à jour (TTL 60 s · deck_readonly).",
            })}
        >
          Toast Succès
        </button>
        <button
          type="button"
          class="ds-btn ds-btn-danger ds-btn-sm"
          onclick={() =>
            toasts.push({
              tone: "danger",
              title: "Source IvoireTVweb déconnectée",
              description: "Timeout 8 s atteint · les autres sources restent actives.",
            })}
        >
          Toast Erreur
        </button>
      </div>
    </article>

    <article class="ds-card ds-col-4">
      <EmptyState
        icon="shield"
        title="Aucun litige ouvert"
        description="Les tables reports et order_disputes contiennent 0 ligne actuellement."
      />
    </article>

    <article class="ds-card ds-col-4">
      <h3 class="card-heading">Skeleton de chargement</h3>
      <Skeleton variant="kpi" />
    </article>
  </div>
</section>

<Drawer
  open={selectedOrder !== null}
  title={selectedOrder ? `Commande ${selectedOrder.id}` : "Détail commande"}
  subtitle={selectedOrder ? `${selectedOrder.buyerName} · ${selectedOrder.district}` : ""}
  onClose={() => (selectedOrder = null)}
>
  {#if selectedOrder}
    <div class="drawer-kv-grid">
      <div class="drawer-kv">
        <span class="kv-label">Montant total</span>
        <strong class="kv-val tabular-nums">{formatFcfa(selectedOrder.amountFcfa)}</strong>
      </div>
      <div class="drawer-kv">
        <span class="kv-label">Commission plateforme</span>
        <strong class="kv-val tabular-nums">{formatFcfa(selectedOrder.commissionFcfa)}</strong>
      </div>
      <div class="drawer-kv">
        <span class="kv-label">Livreur assigné</span>
        <span>{selectedOrder.courierName}</span>
      </div>
      <div class="drawer-kv">
        <span class="kv-label">Horodatage (Abidjan)</span>
        <span class="tabular-nums">{formatAbidjanDate(selectedOrder.createdAt, "datetime")}</span>
      </div>
      <div class="drawer-kv span-2">
        <span class="kv-label">Téléphone acheteur (masqué par défaut)</span>
        <div class="pii-row">
          <code class="mono">
            {phoneRevealed
              ? selectedOrder.buyerPhoneRaw
              : maskSensitiveValue(selectedOrder.buyerPhoneRaw, "phone")}
          </code>
          <button
            type="button"
            class="ds-btn ds-btn-subtle ds-btn-sm"
            onclick={() => (phoneRevealed ? (phoneRevealed = false) : revealPhone())}
          >
            <AppIcon name={phoneRevealed ? "eye-off" : "eye"} size={13} />
            <span>{phoneRevealed ? "Masquer" : "Révéler"}</span>
          </button>
        </div>
      </div>
    </div>

    <div class="timeline-block">
      <h2 class="card-heading">Chronologie livraison & escrow</h2>
      <ol class="timeline-list">
        {#each selectedOrder.timeline as step (step.label)}
          <li class:is-done={step.done}>
            <span class="tl-dot" aria-hidden="true"></span>
            <span class="tl-text">{step.label}</span>
            <span class="tl-time mono">{formatAbidjanDate(step.at, "time")}</span>
          </li>
        {/each}
      </ol>
    </div>
  {/if}

  {#snippet footer()}
    <button type="button" class="ds-btn ds-btn-ghost" onclick={() => (selectedOrder = null)}>
      Fermer
    </button>
    <button
      type="button"
      class="ds-btn ds-btn-primary"
      onclick={() => {
        if (!selectedOrder) return;
        toasts.push({
          tone: "neutral",
          title: "Mode lecture seule (étape 1)",
          description: `Aucune mutation exécutée sur ${selectedOrder.id}.`,
        });
      }}
    >
      Vérifier la commande
    </button>
  {/snippet}
</Drawer>

<style>
  .showcase-section { display: flex; flex-direction: column; gap: 16px; }
  .section-head { display: flex; align-items: flex-end; justify-content: space-between; gap: 12px; }
  .section-title { margin: 0; font-size: 16px; font-weight: 600; color: var(--text); letter-spacing: -0.01em; }
  .section-desc { margin: 2px 0 0; font-size: 13px; color: var(--muted); }
  .card-heading { margin: 0 0 12px; font-size: 13.5px; font-weight: 600; color: var(--text); }
  .state-card { display: flex; flex-direction: column; gap: 16px; }
  .badge-cluster { display: flex; flex-wrap: wrap; gap: 8px; }
  .overlay-btns { display: flex; flex-wrap: wrap; gap: 8px; margin-top: auto; }
  .drawer-kv-grid { display: grid; grid-template-columns: repeat(2, minmax(0, 1fr)); gap: 12px; padding: 14px; border-radius: 10px; background: var(--surface-2); border: 1px solid var(--border); }
  .drawer-kv { display: flex; flex-direction: column; gap: 4px; font-size: 13px; color: var(--text); }
  .span-2 { grid-column: span 2; }
  .kv-label { font-size: 11.5px; color: var(--muted); }
  .kv-val { font-size: 16px; font-weight: 600; }
  .pii-row { display: flex; align-items: center; justify-content: space-between; gap: 10px; }
  .timeline-block { display: flex; flex-direction: column; gap: 4px; }
  .timeline-list { list-style: none; margin: 0; padding: 0; display: flex; flex-direction: column; gap: 10px; }
  .timeline-list li { display: flex; align-items: center; gap: 10px; font-size: 13px; color: var(--muted); }
  .timeline-list li.is-done { color: var(--text); }
  .tl-dot { width: 8px; height: 8px; border-radius: 50%; background: var(--border-strong); flex-shrink: 0; }
  .timeline-list li.is-done .tl-dot { background: var(--ok); }
  .tl-text { flex: 1; }
  .tl-time { font-size: 12px; color: var(--muted); }
</style>
