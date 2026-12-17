<script lang="ts">
  import { localized } from '../../lib/i18n.svelte'
  import { formatSecs, KIND_LABEL, sideTeams, signed, speakerName, voteShift } from '../../lib/timing'
  import { run, showScreen } from '../../lib/toast.svelte'
  import type { Snapshot, Tally, Verdict, VotePhase } from '../../lib/types'
  import VoteBar from '../../lib/VoteBar.svelte'

  const T = localized({
    pl: {
      before: 'Głosowanie przed debatą',
      after: 'Głosowanie po debacie',
      draw: 'Remis',
      none: 'Nie ogłoszono',
      yes: (team: string) => `Za (${team})`,
      no: (team: string) => `Przeciw (${team})`,
      abstain: 'Wstrzymujący się',
      save: 'Zapisz wynik',
      clear: 'Wyczyść',
      saved: 'Zapisany wynik',
      notSaved: 'Wynik nie został jeszcze zapisany.',
      verdict: 'Werdykt',
      shift: 'Zmiana poparcia:',
      leader: 'Więcej osób przekonała strona',
      tie: 'Obie strony przekonały tyle samo osób.',
      shiftHint: 'Po zapisaniu obu głosowań pojawi się tu zmiana poparcia, pomocna przy werdykcie.',
      onScreen: 'Wyniki są na ekranie',
      show: 'Pokaż wyniki na ekranie',
      summary: 'Podsumowanie czasu',
      nobody: 'Nikt jeszcze nie przemawiał.',
      speaker: 'Mówca',
      kind: 'Rodzaj',
      time: 'Czas',
      limit: 'Limit',
      pois: 'Inf.',
    },
    en: {
      before: 'Vote before the debate',
      after: 'Vote after the debate',
      draw: 'Draw',
      none: 'Not announced',
      yes: (team: string) => `For (${team})`,
      no: (team: string) => `Against (${team})`,
      abstain: 'Abstaining',
      save: 'Save result',
      clear: 'Clear',
      saved: 'Saved result',
      notSaved: 'No result saved yet.',
      verdict: 'Verdict',
      shift: 'Change in support:',
      leader: 'More people were won over by',
      tie: 'Both sides won over the same number of people.',
      shiftHint: 'Once both votes are saved, the change in support appears here to help with the verdict.',
      onScreen: 'Results are on screen',
      show: 'Show results on screen',
      summary: 'Time summary',
      nobody: 'Nobody has spoken yet.',
      speaker: 'Speaker',
      kind: 'Type',
      time: 'Time',
      limit: 'Limit',
      pois: 'POI',
    },
  })

  let { snap }: { snap: Snapshot } = $props()
  const teams = $derived(sideTeams(snap))

  const PHASES: VotePhase[] = ['before', 'after']
  const VERDICTS = $derived<{ id: Verdict | null; label: string }[]>([
    { id: 'proposition', label: teams[0].name },
    { id: 'opposition', label: teams[1].name },
    { id: 'draw', label: T.draw },
    { id: null, label: T.none },
  ])

  const empty = (): Tally => ({ yes: 0, no: 0, abstain: 0 })
  let drafts = $state<Record<VotePhase, Tally>>({ before: empty(), after: empty() })

  // Mirror saved results, also when another panel saves them.
  $effect(() => {
    drafts.before = { ...(snap.votes.before ?? empty()) }
  })
  $effect(() => {
    drafts.after = { ...(snap.votes.after ?? empty()) }
  })

  const shift = $derived(voteShift(snap))
  const spoken = $derived(snap.turns.filter((t) => t.elapsedMs > 0))

  function clampVotes(v: number | null) {
    return Math.min(100_000, Math.max(0, Math.round(v ?? 0)))
  }

  const clear = (phase: VotePhase) => run({ type: 'setVotes', phase, tally: null })
</script>

<div class="results">
  <div class="col">
    {#each PHASES as phase (phase)}
      {@const saved = snap.votes[phase]}
      <form
        class="card"
        onsubmit={(e) => {
          e.preventDefault()
          run({ type: 'setVotes', phase, tally: { ...drafts[phase] } })
        }}
      >
        <h2>{T[phase]}</h2>
        <div class="tally">
          <label class="field side-0">
            <span>{T.yes(teams[0].name)}</span>
            <input class="input" type="number" min="0" bind:value={() => drafts[phase].yes, (v) => (drafts[phase].yes = clampVotes(v))} />
          </label>
          <label class="field side-1">
            <span>{T.no(teams[1].name)}</span>
            <input class="input" type="number" min="0" bind:value={() => drafts[phase].no, (v) => (drafts[phase].no = clampVotes(v))} />
          </label>
          <label class="field side-none">
            <span>{T.abstain}</span>
            <input class="input" type="number" min="0" bind:value={() => drafts[phase].abstain, (v) => (drafts[phase].abstain = clampVotes(v))} />
          </label>
        </div>
        <div class="row">
          <button class="btn primary">{T.save}</button>
          <button type="button" class="btn" disabled={!saved} onclick={() => clear(phase)}>{T.clear}</button>
        </div>
        {#if saved}
          <VoteBar tally={saved} {teams} label={T.saved} />
        {:else}
          <p class="hint">{T.notSaved}</p>
        {/if}
      </form>
    {/each}
  </div>

  <div class="col">
    <section class="card">
      <h2>{T.verdict}</h2>
      {#if shift}
        <p>
          {T.shift} <strong class="side-0 tint">{teams[0].name} {signed(shift.yes)}</strong>,
          <strong class="side-1 tint">{teams[1].name} {signed(shift.no)}</strong>.
          {#if shift.leader !== null}
            {T.leader} <strong>{teams[shift.leader].name}</strong>.
          {:else}
            {T.tie}
          {/if}
        </p>
      {:else}
        <p class="hint">{T.shiftHint}</p>
      {/if}
      <div class="segmented" role="radiogroup" aria-label={T.verdict}>
        {#each VERDICTS as v (v.id)}
          <button role="radio" aria-checked={snap.verdict === v.id} onclick={() => run({ type: 'setVerdict', verdict: v.id })}>
            {v.label}
          </button>
        {/each}
      </div>
      <button
        class="btn primary"
        disabled={snap.screen === 'results'}
        onclick={() => showScreen(snap.screen, 'results')}
      >
        {snap.screen === 'results' ? T.onScreen : T.show}
      </button>
    </section>

    <section class="card">
      <h2>{T.summary}</h2>
      {#if spoken.length === 0}
        <p class="hint">{T.nobody}</p>
      {:else}
        <table>
          <thead>
            <tr>
              <th scope="col">{T.speaker}</th>
              <th scope="col">{T.kind}</th>
              <th scope="col" class="num">{T.time}</th>
              <th scope="col" class="num">{T.limit}</th>
              <th scope="col" class="num">{T.pois}</th>
            </tr>
          </thead>
          <tbody>
            {#each spoken as t (t.id)}
              {@const over = t.elapsedMs > t.durationSecs * 1000}
              <tr class="side-{t.side ?? 'none'}">
                <td><span class="dot"></span>{speakerName(snap, t)}</td>
                <td>{KIND_LABEL[t.kind]}</td>
                <td class="num" class:over>{formatSecs(Math.round(t.elapsedMs / 1000))}</td>
                <td class="num">{formatSecs(t.durationSecs)}</td>
                <td class="num">{t.kind === 'speech' ? t.pois : ''}</td>
              </tr>
            {/each}
          </tbody>
        </table>
      {/if}
    </section>
  </div>
</div>

<style>
  .results {
    display: grid;
    grid-template-columns: 1fr 1fr;
    gap: var(--space-5);
    padding: var(--space-5);
    align-items: start;
    max-width: 1500px;
    width: 100%;
    margin: 0 auto;
  }
  .col {
    display: grid;
    gap: var(--space-5);
  }
  h2 {
    font-size: 0.8rem;
    font-weight: 650;
    letter-spacing: 0.08em;
    text-transform: uppercase;
    color: var(--text-muted);
  }
  .tally {
    display: grid;
    grid-template-columns: repeat(3, 1fr);
    gap: var(--space-3);
  }
  .tally .field > span {
    color: var(--side);
  }
  .row {
    display: flex;
    gap: var(--space-2);
  }
  .hint {
    font-size: 0.875rem;
    color: var(--text-muted);
  }
  .tint {
    color: var(--side);
  }
  table {
    width: 100%;
    border-collapse: collapse;
    font-size: 0.9rem;
  }
  th {
    text-align: left;
    font-weight: 600;
    color: var(--text-muted);
    padding: var(--space-2);
    border-bottom: 1px solid var(--border);
  }
  td {
    padding: var(--space-2);
    border-bottom: 1px solid var(--border);
  }
  .num {
    text-align: right;
    font-variant-numeric: tabular-nums;
  }
  td.over {
    color: var(--danger);
    font-weight: 600;
  }
  .dot {
    display: inline-block;
    width: 8px;
    height: 8px;
    margin-right: var(--space-2);
    border-radius: 50%;
    background: var(--side);
  }

  @media (max-width: 960px) {
    .results {
      grid-template-columns: 1fr;
      padding: var(--space-3);
    }
  }
  @media (max-width: 560px) {
    .tally {
      grid-template-columns: 1fr;
    }
  }
</style>
