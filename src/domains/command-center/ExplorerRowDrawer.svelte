<script lang="ts">
  import Badge from "../design-system/Badge.svelte";
  import Drawer from "../design-system/Drawer.svelte";
  import type { ColumnSchema } from "../data-source/generated-types";
  import AppIcon from "../shell/AppIcon.svelte";
  import { extractRowTimeline } from "./row-timeline";
  import { formatDrawerFieldValue } from "./table-cell-formatter";

  interface Props {
    tableName: string;
    columns: readonly ColumnSchema[];
    row: Record<string, unknown> | null;
    pkValue: string | null;
    revealedCells: Readonly<Record<string, string>>;
    onClose: () => void;
    onReveal: (col: ColumnSchema) => void;
    onNavigateForeignKey?: (targetTable: string, targetColumn: string, value: string) => void;
    onCopyValue?: (value: string, label: string) => void;
  }

  let {
    tableName,
    columns,
    row,
    pkValue,
    revealedCells,
    onClose,
    onReveal,
    onNavigateForeignKey,
    onCopyValue,
  }: Props = $props();

  let timelineSteps = $derived(row ? extractRowTimeline(row, columns) : []);
</script>

<Drawer
  open={row !== null}
  title={tableName ? `Ligne · ${tableName}` : "Détail"}
  subtitle={pkValue ? `#${pkValue}` : ""}
  {onClose}
>
  {#if row}
    {#if timelineSteps.length >= 2}
      <div class="ds-card-nested timeline-box">
        <div class="tl-title">Chronologie</div>
        <ol class="tl-list">
          {#each timelineSteps as step (step.column)}
            <li class="tl-item">
              <Badge tone={step.tone} dot size="sm">{step.label}</Badge>
              <span class="mono tl-date">{step.formatted}</span>
            </li>
          {/each}
        </ol>
      </div>
    {/if}

    <div class="row-fields">
      {#each columns as col (col.name)}
        {@const revKey = pkValue ? `${pkValue}:${col.name}` : ""}
        {@const revealed = revKey ? revealedCells[revKey] : undefined}
        {@const formatted = formatDrawerFieldValue(col, row[col.name])}
        {@const canCopy = !formatted.isNull && (col.sensitivity !== "masked" || Boolean(revealed)) && col.sensitivity !== "presenceOnly"}
        <div class="ds-card-nested field-box">
          <div class="field-top">
            <span class="mono field-name">{col.name}</span>
            <div class="field-badges">
              {#if col.sensitivity === "masked"}
                <Badge tone="warn" size="sm">Masqué</Badge>
              {:else if col.sensitivity === "presenceOnly"}
                <Badge tone="accent" size="sm">Document</Badge>
              {/if}
              {#if canCopy && onCopyValue}
                <button
                  type="button"
                  class="ds-btn ds-btn-ghost ds-btn-sm copy-mini"
                  title="Copier"
                  aria-label="Copier {col.name}"
                  onclick={() => onCopyValue(revealed ?? (formatted.isJson ? formatted.text : String(row[col.name] ?? "")), col.name)}
                >
                  <AppIcon name="copy" size={12} />
                </button>
              {/if}
            </div>
          </div>
          <div class="field-val-row">
            {#if revealed}
              <span class="field-val mono">{revealed}</span>
            {:else if formatted.isNull}
              <span class="null-pill">NULL</span>
            {:else if formatted.isJson}
              <pre class="json-pre mono">{formatted.text}</pre>
            {:else}
              <span class="field-val" class:mono={col.sensitivity === "masked" || col.isPrimaryKey}>
                {formatted.text}
              </span>
            {/if}
            <div class="field-actions">
              {#if col.foreignKey && row[col.name] !== null && row[col.name] !== undefined && onNavigateForeignKey}
                <button
                  type="button"
                  class="ds-btn ds-btn-subtle ds-btn-sm"
                  onclick={() =>
                    onNavigateForeignKey(
                      col.foreignKey!.targetTable,
                      col.foreignKey!.targetColumn,
                      String(row[col.name]),
                    )}
                >
                  <span class="mono">{col.foreignKey.targetTable}</span>
                  <AppIcon name="chevron-right" size={13} />
                </button>
              {/if}
              {#if col.sensitivity === "masked" && !revealed && pkValue}
                <button type="button" class="ds-btn ds-btn-subtle ds-btn-sm" onclick={() => onReveal(col)}>
                  <AppIcon name="eye" size={13} />
                  <span>Révéler</span>
                </button>
              {/if}
            </div>
          </div>
        </div>
      {/each}
    </div>
  {/if}
</Drawer>

<style>
  .row-fields { display: flex; flex-direction: column; gap: 10px; }
  .field-box { display: flex; flex-direction: column; gap: 6px; }
  .field-top, .field-val-row, .field-actions, .field-badges { display: flex; align-items: center; justify-content: space-between; gap: 8px; }
  .field-name { font-size: 11.5px; color: var(--muted); }
  .field-val { font-size: 13.5px; word-break: break-word; }
  .copy-mini { width: 24px; height: 24px; padding: 0; }
  .null-pill { font-family: var(--font-mono, monospace); font-size: 11px; color: var(--muted); padding: 1px 6px; border-radius: 5px; border: 1px solid var(--border); }
  .json-pre { margin: 0; padding: 8px 10px; border-radius: 7px; border: 1px solid var(--border); background: var(--bg-input); font-size: 11.5px; line-height: 1.5; max-height: 180px; overflow: auto; flex: 1; }
  .timeline-box { margin-bottom: 12px; display: flex; flex-direction: column; gap: 8px; }
  .tl-title { font-size: 11.5px; font-weight: 600; color: var(--muted); text-transform: uppercase; letter-spacing: 0.04em; }
  .tl-list { list-style: none; margin: 0; padding: 0; display: flex; flex-direction: column; gap: 6px; }
  .tl-item { display: flex; align-items: center; justify-content: space-between; gap: 8px; }
  .tl-date { font-size: 11.5px; color: var(--muted); }
</style>
