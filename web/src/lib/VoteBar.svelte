<script lang="ts">
  import { localized, plural } from './i18n.svelte'
  import type { Tally, Team } from './types'

  let { tally, teams, label }: { tally: Tally; teams: [Team, Team]; label: string } = $props()

  const total = $derived(tally.yes + tally.no + tally.abstain)
  const pct = (n: number) => (total ? Math.round((n / total) * 100) : 0)
  const T = localized({
    pl: {
      yes: (team: string) => `Za (${team})`,
      abstain: 'Wstrzymujący się',
      no: (team: string) => `Przeciw (${team})`,
      votes: (n: number) => `${n} ${plural(n, 'głos', 'głosy', 'głosów')}`,
      aria: (label: string, t: Tally) => `${label}: za ${t.yes}, wstrzymujący się ${t.abstain}, przeciw ${t.no}`,
    },
    en: {
      yes: (team: string) => `For (${team})`,
      abstain: 'Abstaining',
      no: (team: string) => `Against (${team})`,
      votes: (n: number) => `${n} ${n === 1 ? 'vote' : 'votes'}`,
      aria: (label: string, t: Tally) => `${label}: for ${t.yes}, abstaining ${t.abstain}, against ${t.no}`,
    },
  })

  const parts = $derived([
    { key: 'yes', cls: 'side-0', name: T.yes(teams[0].name), n: tally.yes },
    { key: 'abstain', cls: 'side-none', name: T.abstain, n: tally.abstain },
    { key: 'no', cls: 'side-1', name: T.no(teams[1].name), n: tally.no },
  ])
</script>

<figure class="votes">
  <figcaption>{label} <span>· {T.votes(total)}</span></figcaption>
  <div class="bar" role="img" aria-label={T.aria(label, tally)}>
    {#each parts as p (p.key)}
      {#if p.n > 0}
        <div class="seg {p.cls}" style:flex-grow={p.n}></div>
      {/if}
    {/each}
    {#if total === 0}
      <div class="seg side-none empty"></div>
    {/if}
  </div>
  <ul class="legend">
    {#each parts as p (p.key)}
      <li class={p.cls}><i></i>{p.name}: <strong>{p.n}</strong> <span>({pct(p.n)}%)</span></li>
    {/each}
  </ul>
</figure>

<style>
  .votes {
    margin: 0;
    display: grid;
    gap: var(--space-2);
  }
  figcaption {
    font-weight: 650;
  }
  figcaption span,
  .legend span {
    color: var(--text-muted);
    font-weight: 400;
  }
  .bar {
    display: flex;
    gap: 3px;
    height: 1.6em;
    border-radius: var(--radius-s);
    overflow: hidden;
    animation: fill 900ms var(--ease-out) 300ms backwards;
  }
  @keyframes fill {
    from {
      clip-path: inset(0 100% 0 0);
    }
  }
  .seg {
    flex-basis: 0;
    min-width: 6px;
    background: var(--side);
    transition: flex-grow 500ms var(--ease-in-out);
  }
  @media (prefers-reduced-motion: reduce) {
    .bar {
      animation-name: fade;
    }
    .seg {
      transition: none;
    }
  }
  .seg.side-none {
    background: color-mix(in srgb, var(--text-muted) 45%, transparent);
  }
  .seg.empty {
    flex-grow: 1;
    background: var(--surface-2);
  }
  .legend {
    display: flex;
    flex-wrap: wrap;
    gap: var(--space-1) var(--space-4);
    margin: 0;
    padding: 0;
    list-style: none;
    font-size: 0.9em;
  }
  .legend li {
    display: flex;
    align-items: center;
    gap: var(--space-1);
  }
  .legend i {
    width: 0.8em;
    height: 0.8em;
    border-radius: 2px;
    background: var(--side);
  }
</style>
