<script lang="ts">
  import Badge from "../design-system/Badge.svelte";
  import EmptyState from "../design-system/EmptyState.svelte";
  import { formatAbidjanDate } from "../design-system/formatters";
  import type { IssueRecord, IssueState } from "./generated-types";
  import { ALL_ISSUE_STATES, getPriorityMeta, groupIssuesByState } from "./issue-meta";

  interface Props {
    issues: readonly IssueRecord[];
    onSelectIssue: (issue: IssueRecord) => void;
    onMoveState: (issueId: string, state: IssueState) => void;
  }

  let { issues, onSelectIssue, onMoveState }: Props = $props();
  let grouped = $derived(groupIssuesByState(issues));
</script>

{#if issues.length === 0}
  <div class="ds-card">
    <EmptyState
      icon="check-circle"
      title="Aucune tâche pour ce filtre"
      description="Créez une issue ci-dessus ou élargissez vos filtres."
    />
  </div>
{:else}
  <div class="list-sections">
    {#each ALL_ISSUE_STATES as stateMeta (stateMeta.id)}
      {@const items = grouped[stateMeta.id]}
      {#if items.length > 0}
        <section class="state-group">
          <header class="group-head">
            <Badge tone={stateMeta.tone} dot size="sm">{stateMeta.label}</Badge>
            <span class="tabular-nums group-cnt">{items.length}</span>
          </header>

          <div class="ds-list-group">
            {#each items as issue (issue.id)}
              {@const prio = getPriorityMeta(issue.priority)}
              <div class="ds-list-row issue-row">
                <button type="button" class="row-main-btn" onclick={() => onSelectIssue(issue)}>
                  <span class="mono issue-id">{issue.identifier}</span>
                  <span class="issue-title">{issue.title}</span>
                </button>

                <div class="row-meta">
                  <span class="proj-chip">{issue.projectKey}</span>
                  <Badge tone={prio.tone} size="sm">{prio.label}</Badge>
                  {#if issue.dueDate}
                    <span class="tabular-nums due-date">
                      {formatAbidjanDate(issue.dueDate, "short")}
                    </span>
                  {/if}
                  <select
                    class="ds-select state-select"
                    aria-label="Statut de {issue.identifier}"
                    value={issue.state}
                    onchange={(e) => onMoveState(issue.id, e.currentTarget.value as IssueState)}
                  >
                    {#each ALL_ISSUE_STATES as opt (opt.id)}
                      <option value={opt.id}>{opt.label}</option>
                    {/each}
                  </select>
                </div>
              </div>
            {/each}
          </div>
        </section>
      {/if}
    {/each}
  </div>
{/if}

<style>
  .list-sections { display: flex; flex-direction: column; gap: 16px; }
  .state-group { display: flex; flex-direction: column; gap: 8px; }
  .group-head { display: flex; align-items: center; gap: 8px; }
  .group-cnt { font-size: 12px; color: var(--muted); }
  .issue-row { flex-wrap: wrap; padding: 8px 12px; }
  .row-main-btn { flex: 1; min-width: 220px; border: none; background: transparent; padding: 0; color: var(--text); display: flex; align-items: center; gap: 10px; text-align: left; cursor: pointer; }
  .row-main-btn:hover .issue-title { text-decoration: underline; }
  .issue-id { font-size: 11.5px; color: var(--muted); min-width: 58px; }
  .issue-title { font-size: 13px; font-weight: 500; }
  .row-meta { display: flex; align-items: center; gap: 8px; flex-wrap: wrap; }
  .proj-chip, .due-date { font-size: 11.5px; color: var(--muted); }
  .state-select { height: 26px; font-size: 11.5px; padding: 0 8px; }
</style>
