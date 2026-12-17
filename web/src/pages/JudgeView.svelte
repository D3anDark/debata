<script lang="ts">
  import { localized, locale, setLang } from '../lib/i18n.svelte'
  import Icon from '../lib/Icon.svelte'
  import JuryCard from '../lib/JuryCard.svelte'
  import type { Sync } from '../lib/sync.svelte'
  import { POSITION, sideTeams, sidesDecided } from '../lib/timing'
  import type { Side } from '../lib/types'

  let { sync, judgeId, onlogout }: { sync: Sync; judgeId: number | null; onlogout: () => void } = $props()

  const SIDES: Side[] = [0, 1]
  const snap = $derived(sync.snap)
  const judge = $derived(snap?.jury?.judges.find((j) => j.id === judgeId))
  const other = $derived(locale.lang === 'pl' ? 'en' : 'pl')

  const T = localized({
    pl: {
      brand: 'Debata oksfordzka',
      judge: 'Sędzia',
      offline: 'Brak połączenia, ponawiam…',
      logout: 'Wyloguj',
      connecting: 'Łączenie z serwerem…',
      motion: 'Teza',
      noMotion: 'Teza nie została jeszcze ustalona',
      undrawn: 'Strona po losowaniu',
      removed: 'Organizator usunął tę kartę. Poproś go o nowy link.',
      switchLang: 'Switch to English',
    },
    en: {
      brand: 'Oxford debate',
      judge: 'Judge',
      offline: 'No connection, retrying…',
      logout: 'Log out',
      connecting: 'Connecting to the server…',
      motion: 'Motion',
      noMotion: 'The motion has not been set yet',
      undrawn: 'Side to be drawn',
      removed: 'The organizer removed this ballot. Ask them for a new link.',
      switchLang: 'Przełącz na polski',
    },
  })
</script>

<div class="judge-view">
  <header>
    <div class="brand">
      <img class="mark" src="/favicon.svg" alt="" />
      <span class="brand-txt">
        <strong>{T.brand}</strong>
        <span class="status" class:on={sync.connected} role="status">
          <i></i>{sync.connected ? T.judge : T.offline}
        </span>
      </span>
    </div>
    <div class="actions">
      <button class="btn small ghost" lang={other} aria-label={T.switchLang} title={T.switchLang} onclick={() => setLang(other)}>
        {other.toUpperCase()}
      </button>
      <button class="btn small ghost" onclick={onlogout}>{T.logout}</button>
    </div>
  </header>

  {#if !snap}
    <p class="note">{T.connecting}</p>
  {:else}
    <main>
      <section class="card intro">
        <p class="eyebrow">{T.motion}</p>
        <h1 class:placeholder={!snap.motion}>{snap.motion || T.noMotion}</h1>
        <div class="teams">
          {#each SIDES as s (s)}
            {@const team = sideTeams(snap)[s]}
            <span class="team side-{s}"><span class="dot"></span>{team.name} <small>{sidesDecided(snap) ? POSITION[s] : T.undrawn}</small></span>
          {/each}
        </div>
      </section>

      <section class="card sheet">
        {#if judge}
          <JuryCard {snap} {judge} />
        {:else}
          <p class="note">{T.removed}</p>
        {/if}
      </section>
    </main>
  {/if}
</div>

<style>
  .judge-view {
    min-height: 100vh;
    display: flex;
    flex-direction: column;
  }
  header {
    position: sticky;
    top: 0;
    z-index: var(--z-overlay);
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: var(--space-3);
    padding: var(--space-3) var(--space-4);
    border-bottom: 1px solid var(--border);
    background: color-mix(in oklab, var(--surface) 88%, transparent);
    backdrop-filter: blur(12px);
  }
  .brand {
    display: flex;
    align-items: center;
    gap: var(--space-3);
  }
  .actions {
    display: flex;
    flex: none;
    gap: var(--space-1);
  }
  .brand {
    min-width: 0;
  }
  .mark {
    width: 34px;
    height: 34px;
  }
  .brand-txt {
    display: grid;
    line-height: 1.25;
  }
  .status {
    display: flex;
    align-items: center;
    gap: 6px;
    font-size: 0.8rem;
    color: var(--danger);
  }
  .status i {
    width: 7px;
    height: 7px;
    border-radius: 50%;
    background: currentColor;
  }
  .status.on {
    color: var(--text-muted);
  }
  .status.on i {
    background: var(--ok);
  }
  main {
    display: grid;
    gap: var(--space-4);
    width: min(1100px, 100%);
    margin: 0 auto;
    padding: var(--space-4);
  }
  .intro h1 {
    font-family: var(--font-display);
    font-size: clamp(1.3rem, 3vw, 1.8rem);
    letter-spacing: -0.02em;
    line-height: 1.2;
  }
  .intro h1.placeholder {
    color: var(--text-muted);
  }
  .teams {
    display: flex;
    flex-wrap: wrap;
    gap: var(--space-2) var(--space-5);
  }
  .team {
    display: flex;
    align-items: baseline;
    gap: var(--space-2);
    font-weight: 600;
  }
  .team small {
    font-weight: 500;
    color: var(--text-muted);
  }
  .dot {
    width: 10px;
    height: 10px;
    border-radius: 50%;
    background: var(--side);
  }
  .sheet {
    display: grid;
    gap: var(--space-5);
  }
  .note {
    padding: var(--space-6);
    text-align: center;
    color: var(--text-muted);
  }
</style>
