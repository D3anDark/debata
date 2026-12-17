<script lang="ts">
  import ScorePicker from './ScorePicker.svelte'
  import { localized } from './i18n.svelte'
  import { POSITION, sideTeams, sidesDecided } from './timing'
  import { run } from './toast.svelte'
  import type { Card, Judge, Side, Snapshot } from './types'

  /** `renamable` is for the panel; a judge sees their name but cannot change it. */
  let { snap, judge, renamable = false }: { snap: Snapshot; judge: Judge; renamable?: boolean } = $props()

  const SPEAKER_MAX = 5
  const TEAM_MAX = 10
  const SIDES: Side[] = [0, 1]
  const T = localized({
    pl: {
      speakerCategories: [
        { label: 'Prezentacja treści', hint: 'Struktura i jasność wypowiedzi, mowa ciała, język.' },
        { label: 'Wypełnienie roli', hint: 'Formalne i merytoryczne wypełnienie roli mówcy.' },
      ],
      roles: [
        'Definicje, interpretacja tezy, zarys linii argumentacyjnej.',
        'Rozwinięcie argumentów: teza, wyjaśnienie, przykład.',
        'Odparcie argumentów strony przeciwnej.',
        'Podsumowanie i zważenie sporu.',
      ],
      teamCategories: [
        { label: 'Interpretacja tezy i stanowiska', hint: 'Definicje, problemy, punkty sporne.' },
        { label: 'Spójność grupy', hint: 'Jedna linia, brak sprzeczności między mówcami.' },
        { label: 'Argumentacja', hint: 'Trafność i siła uzasadnień.' },
        { label: 'Kontrargumentacja', hint: 'Reakcja na argumenty przeciwnika.' },
        {
          label: 'Pytania',
          hint: 'Przyjęcie co najmniej 2 informacji (każda odrzucona to minus 1 pkt), jakość odpowiedzi i zadanych pytań.',
        },
      ],
      ballot: 'Karta sędziego',
      individual: 'Ocena indywidualna',
      speaker: (n: number) => `Mówca ${n}`,
      speakerScore: (category: string, n: number, team: string) => `${category}, mówca ${n}, ${team}`,
      individualTotal: 'suma indywidualna',
      teamScores: 'Ocena drużynowa',
      teamTotal: 'Suma drużynowa',
      incomplete: 'Karta niepełna. Do czasu jej uzupełnienia liczy się wskazanie sędziego poniżej.',
      tie: 'Remis punktowy. Rozstrzyga wskazanie sędziego poniżej.',
      resultLead: 'Wynik karty: wygrywa',
      resultWins: '',
      pick: 'Wskazanie sędziego',
      winner: 'Zwycięzca według sędziego',
      winnerOf: (name: string) => `Zwycięzca według sędziego ${name}`,
      none: 'Brak',
    },
    en: {
      speakerCategories: [
        { label: 'Delivery', hint: 'Structure and clarity of the speech, body language, use of language.' },
        { label: 'Role fulfillment', hint: "Fulfilling the speaker's role in both form and substance." },
      ],
      roles: [
        'Definitions, interpretation of the motion, outline of the case.',
        'Developing the arguments: claim, explanation, example.',
        "Rebutting the other side's arguments.",
        'Summary and weighing of the clash.',
      ],
      teamCategories: [
        { label: 'Interpretation of the motion and stance', hint: 'Definitions, problems, points of contention.' },
        { label: 'Team consistency', hint: 'One line of argument, no contradictions between speakers.' },
        { label: 'Argumentation', hint: 'Relevance and strength of reasoning.' },
        { label: 'Rebuttal', hint: "Response to the opponents' arguments." },
        {
          label: 'Questions',
          hint: 'Accepting at least 2 points of information (minus 1 point for each one declined), quality of the answers and of the questions asked.',
        },
      ],
      ballot: "Judge's ballot",
      individual: 'Individual scores',
      speaker: (n: number) => `Speaker ${n}`,
      speakerScore: (category: string, n: number, team: string) => `${category}, speaker ${n}, ${team}`,
      individualTotal: 'individual total',
      teamScores: 'Team scores',
      teamTotal: 'Team total',
      incomplete: "Ballot incomplete. Until it is complete, the judge's pick below counts.",
      tie: "Tied on points. The judge's pick below decides.",
      resultLead: 'Ballot result:',
      resultWins: 'wins ',
      pick: "Judge's pick",
      winner: 'Winner according to the judge',
      winnerOf: (name: string) => `Winner according to judge ${name}`,
      none: 'None',
    },
  })

  const teams = $derived(sideTeams(snap))
  const mode = $derived(snap.jury?.mode ?? 'vote')
  const scoring = $derived(mode !== 'vote')
  const advanced = $derived(mode === 'advanced')
  const decided = $derived(sidesDecided(snap))
  /** Speech order: speaker 1 of each side, then speaker 2, and so on. */
  const slots = $derived(
    Array.from({ length: Math.max(teams[0].speakers.length, teams[1].speakers.length) }, (_, i) => i),
  )

  let nameDraft = $state('')
  $effect(() => {
    nameDraft = judge.name
  })

  const sum = (values: (number | null)[]) => values.reduce<number>((a, v) => a + (v ?? 0), 0)
  const filled = (values: (number | null)[]) => values.every((v) => v !== null)

  function speakerScores(card: Card, side: Side, slot: number): (number | null)[] {
    return card.speakers[side][slot] ?? [null, null]
  }
  function sideSums(card: Card, side: Side) {
    const slots = advanced ? teams[side].speakers.map((_, i) => speakerScores(card, side, i)) : []
    const individual = sum(slots.flat())
    const team = sum(card.team[side])
    const max = slots.length * SPEAKER_MAX * T.speakerCategories.length + TEAM_MAX * T.teamCategories.length
    return { individual, team, total: individual + team, max, complete: filled(slots.flat()) && filled(card.team[side]) }
  }
  const sums = $derived(SIDES.map((s) => sideSums(judge.card, s)))
  const cardWinner = $derived<Side>(sums[0].total > sums[1].total ? 0 : 1)
</script>

<header class="sheet-head">
  {#if renamable}
    <form
      class="rename"
      onsubmit={(e) => {
        e.preventDefault()
        if (nameDraft.trim() !== judge.name) run({ type: 'saveJudge', id: judge.id, name: nameDraft })
      }}
    >
      <label class="field">
        <span>{T.ballot}</span>
        <input class="input" maxlength="60" bind:value={nameDraft} onblur={(e) => e.currentTarget.form?.requestSubmit()} />
      </label>
    </form>
  {:else}
    <div>
      <h4>{T.ballot}</h4>
      <p class="judge-name">{judge.name}</p>
    </div>
  {/if}
  {#if scoring}
    <div class="score">
      {#each SIDES as s (s)}
        <span class="side-{s}"><strong>{sums[s].total}</strong> / {sums[s].max}</span>
      {/each}
    </div>
  {/if}
</header>

{#if scoring}
  {#if advanced}
    <section class="individual">
      <h4>{T.individual}</h4>
      <ul class="legend hint small">
        {#each T.speakerCategories as c (c.label)}<li><strong>{c.label}</strong>: {c.hint}</li>{/each}
      </ul>
      <div class="pairs">
        {#each slots as slot (slot)}
          {#each SIDES as s (s)}
            {#if slot < teams[s].speakers.length}
              {@const speaker = teams[s].speakers[slot]}
              {@const scores = speakerScores(judge.card, s, slot)}
              <div class="block speaker side-{s}">
                <div class="block-head">
                  <span><strong>{T.speaker(slot + 1)}</strong>{speaker ? ` · ${speaker}` : ''}</span>
                  <span class="sub">{sum(scores)} / 10</span>
                </div>
                <p class="who"><span class="dot"></span>{teams[s].name}{decided ? ` · ${POSITION[s]}` : ''}</p>
                {#if T.roles[slot]}<p class="hint small">{T.roles[slot]}</p>{/if}
                {#each T.speakerCategories as c, category (category)}
                  <div class="line">
                    <span class="label">{c.label}</span>
                    <ScorePicker
                      value={scores[category]}
                      max={SPEAKER_MAX}
                      label={T.speakerScore(c.label, slot + 1, teams[s].name)}
                      onpick={(value) => run({ type: 'scoreSpeaker', judge: judge.id, side: s, slot, category, value })}
                    />
                  </div>
                {/each}
              </div>
            {/if}
          {/each}
        {/each}
      </div>
      <div class="totals">
        {#each SIDES as s (s)}
          <p class="total side-{s}">
            {teams[s].name}: {T.individualTotal} <strong>{sums[s].individual}</strong> / {teams[s].speakers.length * 10}
          </p>
        {/each}
      </div>
    </section>
  {/if}

  <div class="sides">
    {#each SIDES as s (s)}
      <div class="side side-{s}">
        <h3><span class="dot"></span>{teams[s].name} <small>{decided ? POSITION[s] : ''}</small></h3>
        <h4>{T.teamScores}</h4>
        {#each T.teamCategories as c, category (category)}
          <div class="block">
            <div class="block-head"><strong>{c.label}</strong></div>
            <p class="hint small">{c.hint}</p>
            <ScorePicker
              value={judge.card.team[s][category]}
              max={TEAM_MAX}
              label="{c.label}, {teams[s].name}"
              onpick={(value) => run({ type: 'scoreTeam', judge: judge.id, side: s, category, value })}
            />
          </div>
        {/each}
        <p class="total">{T.teamTotal} <strong>{sums[s].team}</strong> / 50</p>
      </div>
    {/each}
  </div>
{/if}

<footer class="decision">
  {#if scoring}
    {#if !sums[0].complete || !sums[1].complete}
      <p class="hint">{T.incomplete}</p>
    {:else if sums[0].total === sums[1].total}
      <p class="hint">{T.tie}</p>
    {:else}
      <p>
        {T.resultLead}
        <strong class="tint side-{cardWinner}">{teams[cardWinner].name}</strong>
        {T.resultWins}({sums[0].total} : {sums[1].total}).
      </p>
    {/if}
  {/if}
  <h4>{scoring ? T.pick : T.winner}</h4>
  <div class="segmented" role="radiogroup" aria-label={T.winnerOf(judge.name)}>
    {#each SIDES as s (s)}
      <button
        role="radio"
        class="side-{s}"
        aria-checked={judge.card.winner === s}
        onclick={() => run({ type: 'setJudgeWinner', judge: judge.id, side: s })}
      >
        {teams[s].name}
      </button>
    {/each}
    <button
      role="radio"
      aria-checked={judge.card.winner === null}
      onclick={() => run({ type: 'setJudgeWinner', judge: judge.id, side: null })}
    >
      {T.none}
    </button>
  </div>
</footer>

<style>
  h4 {
    font-size: 0.8rem;
    font-weight: 650;
    letter-spacing: 0.08em;
    text-transform: uppercase;
    color: var(--text-muted);
  }
  h3 {
    display: flex;
    align-items: baseline;
    gap: var(--space-2);
    font-size: 1.125rem;
  }
  h3 small {
    font-size: 0.8rem;
    font-weight: 500;
    color: var(--text-muted);
  }
  .hint {
    font-size: 0.875rem;
    color: var(--text-muted);
  }
  .hint.small {
    font-size: 0.8rem;
  }
  .tint {
    color: var(--side);
  }
  .dot {
    display: inline-block;
    width: 10px;
    height: 10px;
    border-radius: 50%;
    background: var(--side);
  }
  .legend {
    display: grid;
    gap: var(--space-1);
    margin: 0;
    padding: 0;
    list-style: none;
  }
  .sheet-head {
    display: flex;
    flex-wrap: wrap;
    justify-content: space-between;
    align-items: end;
    gap: var(--space-4);
  }
  .rename {
    flex: 1;
    max-width: 360px;
  }
  .judge-name {
    font-family: var(--font-display);
    font-size: 1.5rem;
    font-weight: 650;
    letter-spacing: -0.01em;
  }
  .score {
    display: flex;
    gap: var(--space-4);
    font-variant-numeric: tabular-nums;
    color: var(--text-muted);
  }
  .score strong {
    font-family: var(--font-display);
    font-size: 1.75rem;
    color: var(--side);
  }
  .individual {
    display: grid;
    gap: var(--space-3);
  }
  .pairs {
    display: grid;
    grid-template-columns: 1fr 1fr;
    gap: var(--space-3) var(--space-5);
  }
  .speaker {
    border-left: 3px solid var(--side);
    background: color-mix(in oklch, var(--side-soft) 45%, var(--surface));
  }
  .speaker.side-0 {
    grid-column: 1;
  }
  .speaker.side-1 {
    grid-column: 2;
  }
  .who {
    display: flex;
    align-items: center;
    gap: var(--space-2);
    font-size: 0.8rem;
    font-weight: 600;
    color: var(--side);
  }
  .totals {
    display: grid;
    grid-template-columns: 1fr 1fr;
    gap: var(--space-5);
  }
  .sides {
    display: grid;
    grid-template-columns: 1fr 1fr;
    gap: var(--space-5);
  }
  .side {
    display: grid;
    align-content: start;
    gap: var(--space-3);
    padding: var(--space-4);
    border-top: 3px solid var(--side);
    border-radius: var(--radius-m);
    background: color-mix(in oklch, var(--side-soft) 45%, transparent);
  }
  .block {
    display: grid;
    gap: var(--space-2);
    padding: var(--space-3);
    border-radius: var(--radius-s);
    background: var(--surface);
  }
  .block-head {
    display: flex;
    justify-content: space-between;
    gap: var(--space-2);
  }
  .sub {
    font-variant-numeric: tabular-nums;
    color: var(--text-muted);
  }
  .line {
    display: flex;
    flex-wrap: wrap;
    justify-content: space-between;
    align-items: center;
    gap: var(--space-2);
  }
  .label {
    font-size: 0.875rem;
  }
  .total {
    text-align: right;
    font-variant-numeric: tabular-nums;
    color: var(--text-muted);
  }
  .total strong {
    color: var(--text);
  }
  .decision {
    display: grid;
    gap: var(--space-3);
    padding-top: var(--space-4);
    border-top: 1px solid var(--border);
  }
  .decision .segmented button[aria-checked='true'] {
    color: var(--side, var(--text));
  }
  @media (max-width: 1200px) {
    .sides,
    .pairs,
    .totals {
      grid-template-columns: 1fr;
    }
    .speaker.side-0,
    .speaker.side-1 {
      grid-column: auto;
    }
  }
</style>
