<script lang="ts">
  import { onDestroy, untrack } from 'svelte'
  import { audioReady, ring, unlockAudio } from '../lib/bell'
  import { useBells } from '../lib/bells.svelte'
  import Coin from '../lib/Coin.svelte'
  import { locale, localized, plural, setLang } from '../lib/i18n.svelte'
  import Icon from '../lib/Icon.svelte'
  import { useNow } from '../lib/now.svelte'
  import { Sync } from '../lib/sync.svelte'
  import { applyTheme, loadTheme, NEXT_THEME, THEME_LABEL, type ThemeChoice } from '../lib/theme'
  import TimerFace from '../lib/TimerFace.svelte'
  import { formatSecs, initials, KIND_LABEL, POSITION, sideTeams, sidesDecided, signed, speakerName, turnRole, voteShift } from '../lib/timing'
  import type { Side } from '../lib/types'
  import VoteBar from '../lib/VoteBar.svelte'

  const T = localized({
    pl: {
      offline: 'Brak połączenia z serwerem, ponawiam…',
      missing: 'Nie ma takiej debaty. Mogła zostać usunięta.',
      home: 'Strona główna',
      connecting: 'Łączenie z serwerem…',
      kicker: 'Debata oksfordzka',
      motionSoon: 'Teza debaty zostanie wkrótce ogłoszona',
      startsIn: (at: string | null) => `Debata zaczyna się ${at ? `o ${at}, za` : 'za'}`,
      startsSoon: 'Debata za chwilę',
      sideTbd: 'Strona po losowaniu',
      speaker: (n: number) => `Mówca ${n}`,
      toss: 'Losowanie stron',
      tossSoon: 'Losowanie za chwilę…',
      results: 'Wyniki debaty',
      verdict: 'Werdykt',
      draw: 'Remis',
      winner: 'Zwycięża',
      counting: 'Trwa obliczanie wyników…',
      juryVotes: 'Głosy jury',
      juryCount: (n: number) => `${plural(n, 'głos', 'głosy', 'głosów')} jury`,
      avgPoints: (p: string) => `średnio ${p} pkt`,
      voteBefore: 'Głosowanie przed debatą',
      voteAfter: 'Głosowanie po debacie',
      shift: 'Zmiana poparcia:',
      motion: 'Teza',
      poi: (n: number, by: string) => `Informacja ${n}${by ? `: ${by}` : ''}`,
      poiOver: 'koniec',
      poiCount: 'Informacje w tej mowie:',
      next: 'Następnie',
      last: 'Ostatnie wystąpienie',
      unlock: 'Kliknij, aby włączyć dzwonek',
      soundOff: 'Wyłącz dzwonek',
      soundOn: 'Włącz dzwonek',
      exitFullscreen: 'Zamknij pełny ekran',
      fullscreen: 'Pełny ekran',
    },
    en: {
      offline: 'No connection to the server, retrying…',
      missing: 'This debate does not exist. It may have been deleted.',
      home: 'Home page',
      connecting: 'Connecting to the server…',
      kicker: 'Oxford-style debate',
      motionSoon: 'The motion will be announced soon',
      startsIn: (at: string | null) => (at ? `The debate starts at ${at}, in` : 'The debate starts in'),
      startsSoon: 'The debate starts shortly',
      sideTbd: 'Side to be drawn',
      speaker: (n: number) => `Speaker ${n}`,
      toss: 'Side draw',
      tossSoon: 'The draw starts shortly…',
      results: 'Debate results',
      verdict: 'Verdict',
      draw: 'Draw',
      winner: 'The winner is',
      counting: 'Counting the results…',
      juryVotes: 'Jury votes',
      juryCount: (n: number) => (n === 1 ? 'jury vote' : 'jury votes'),
      avgPoints: (p: string) => `average ${p} points`,
      voteBefore: 'Vote before the debate',
      voteAfter: 'Vote after the debate',
      shift: 'Change in support:',
      motion: 'Motion',
      poi: (n: number, by: string) => `Point of information ${n}${by ? `: ${by}` : ''}`,
      poiOver: 'over',
      poiCount: 'Points of information in this speech:',
      next: 'Up next',
      last: 'Final speech',
      unlock: 'Click to enable the bell',
      soundOff: 'Mute the bell',
      soundOn: 'Unmute the bell',
      exitFullscreen: 'Exit full screen',
      fullscreen: 'Full screen',
    },
  })

  const IDLE_MS = 2500
  const POI_LINGER_MS = 5000

  /** `preview`: the panel's embedded copy, silent and without controls. */
  let { room, preview = false }: { room: string; preview?: boolean } = $props()

  const sync = new Sync(untrack(() => room))
  onDestroy(() => sync.close())

  const snap = $derived(sync.snap)
  const turn = $derived(snap?.turns[snap.current])
  const next = $derived(snap?.turns[snap.current + 1])
  const running = $derived(snap?.live.running ?? false)
  const now = useNow(() => running || snap?.live.poiElapsedMs != null || snap?.live.prepLeftMs != null)
  const prepLeft = $derived(sync.prepLeftAt(now.value))
  const elapsed = $derived(sync.elapsedAt(now.value))
  const poiElapsed = $derived(sync.poiElapsedAt(now.value))
  const poiLeft = $derived(
    snap && poiElapsed != null ? snap.settings.poiSecs * 1000 - poiElapsed : null,
  )
  const shift = $derived(snap ? voteShift(snap) : null)

  // The audience screen speaks the debate's language, not the device's;
  // leaving it for another route restores the device's.
  const deviceLang = locale.lang
  const debateLang = $derived(snap?.settings.language)
  $effect(() => {
    if (debateLang) setLang(debateLang, false)
  })
  onDestroy(() => setLang(deviceLang, false))

  let soundOn = $state(untrack(() => !preview) && localStorage.getItem('debata.sound') !== 'off')
  let audioOk = $state(audioReady())
  let theme = $state<ThemeChoice>(loadTheme())
  let fullscreen = $state(!!document.fullscreenElement)
  let idle = $state(false)

  useBells(
    () => ({ turn, settings: snap?.settings, elapsed, running }),
    () => soundOn,
  )

  async function toggleSound() {
    soundOn = !soundOn
    localStorage.setItem('debata.sound', soundOn ? 'on' : 'off')
    if (soundOn) {
      audioOk = await unlockAudio()
      ring(1)
    }
  }

  function toggleFullscreen() {
    if (document.fullscreenElement) document.exitFullscreen()
    else document.documentElement.requestFullscreen().catch(() => {})
  }

  function cycleTheme() {
    theme = NEXT_THEME[theme]
    applyTheme(theme)
  }

  // Any interaction may unlock audio; browsers refuse it without a gesture.
  $effect(() => {
    if (audioOk || !soundOn) return
    const unlock = async () => {
      audioOk = await unlockAudio()
    }
    window.addEventListener('pointerdown', unlock)
    window.addEventListener('keydown', unlock)
    return () => {
      window.removeEventListener('pointerdown', unlock)
      window.removeEventListener('keydown', unlock)
    }
  })

  $effect(() => {
    if (preview) return
    let timer: ReturnType<typeof setTimeout>
    const wake = () => {
      idle = false
      clearTimeout(timer)
      timer = setTimeout(() => (idle = true), IDLE_MS)
    }
    const onKey = (e: KeyboardEvent) => {
      wake()
      if (e.key === 'f' || e.key === 'F') toggleFullscreen()
    }
    const onFs = () => (fullscreen = !!document.fullscreenElement)
    wake()
    window.addEventListener('pointermove', wake)
    window.addEventListener('keydown', onKey)
    document.addEventListener('fullscreenchange', onFs)
    return () => {
      clearTimeout(timer)
      window.removeEventListener('pointermove', wake)
      window.removeEventListener('keydown', onKey)
      document.removeEventListener('fullscreenchange', onFs)
    }
  })

  // Keep a projector laptop from dimming mid-debate. The lock drops whenever
  // the tab is hidden, so it is requested again on return.
  $effect(() => {
    if (preview || !('wakeLock' in navigator)) return
    let lock: WakeLockSentinel | null = null
    let disposed = false
    const acquire = async () => {
      if (document.visibilityState !== 'visible' || lock) return
      try {
        const l = await navigator.wakeLock.request('screen')
        if (disposed) {
          l.release()
          return
        }
        lock = l
        l.addEventListener('release', () => (lock = null))
      } catch {
        // Denied by battery saver or policy; the screen simply may dim.
      }
    }
    acquire()
    document.addEventListener('visibilitychange', acquire)
    return () => {
      disposed = true
      document.removeEventListener('visibilitychange', acquire)
      lock?.release()
    }
  })

  // Server age plus the time this snapshot has waited here, so every screen
  // shows the same moment of the flip.
  const tossAge = () => (snap?.live.tossAgeMs ?? 0) + Math.max(0, performance.now() - sync.receivedAt)

  function speechesOf(side: Side) {
    if (!snap) return []
    return snap.turns
      .map((t, index) => ({ t, index }))
      .filter(({ t }) => t.kind === 'speech' && t.side === side)
  }
</script>

<main class="display" class:idle class:tinted={snap?.screen === 'lobby' || snap?.screen === 'toss'}>
  {#if !sync.connected && !sync.missing}
    <div class="offline" role="alert">{T.offline}</div>
  {/if}

  {#if sync.missing}
    <p class="loading">{T.missing} <a href="#/">{T.home}</a></p>
  {:else if !snap}
    <p class="loading">{T.connecting}</p>
  {:else}
    {@const teams = sideTeams(snap)}
    {@const decided = sidesDecided(snap)}
    {#if snap.screen === 'lobby'}
    <section class="lobby">
      <p class="kicker enter">{T.kicker}</p>
      <h1 class="motion enter" class:placeholder={!snap.motion}>
        {snap.motion || T.motionSoon}
      </h1>
      {#if prepLeft !== null}
        <p class="prep enter" role="timer">
          {#if prepLeft > 0}
            <span>{T.startsIn(snap.prepStartAt)}</span>
            <strong>{formatSecs(Math.ceil(prepLeft / 1000))}</strong>
          {:else}
            <strong class="soon">{T.startsSoon}</strong>
          {/if}
        </p>
      {/if}
      <div class="versus enter">
        {#each teams as team, side (side)}
          <div class="team side-{decided ? side : 'none'}">
            <span class="monogram" aria-hidden="true">{initials(team.name)}</span>
            <p class="position">{decided ? POSITION[side] : T.sideTbd}</p>
            <h2>{team.name}</h2>
            <ol>
              {#each team.speakers as name, i (i)}
                <li><span class="num">{i + 1}</span>{name || T.speaker(i + 1)}</li>
              {/each}
            </ol>
          </div>
          {#if side === 0}<span class="vs" aria-hidden="true">vs</span>{/if}
        {/each}
      </div>
    </section>
  {:else if snap.screen === 'toss'}
    <section class="toss-screen">
      <p class="kicker enter">{T.toss}</p>
      {#if snap.toss}
        {#key snap.toss.id}
          <Coin names={snap.toss.names} ageMs={tossAge()} size={240}>
            <div class="toss-result">
              {#each [0, 1] as const as side (side)}
                <div class="side-{side}">
                  <span>{POSITION[side]}</span>
                  <strong>{snap.toss.names[side]}</strong>
                </div>
              {/each}
            </div>
          </Coin>
        {/key}
      {:else}
        <p class="pending">{T.tossSoon}</p>
      {/if}
    </section>
  {:else if snap.screen === 'results'}
    <section class="results">
      <p class="kicker enter">{T.results}</p>
      {#if snap.motion}<h1 class="motion small enter">{snap.motion}</h1>{/if}
      {#if snap.verdict}
        <div class="verdict reveal {snap.verdict === 'draw' ? 'side-none' : snap.verdict === 'proposition' ? 'side-0' : 'side-1'}">
          {#if snap.verdict === 'draw'}
            <span>{T.verdict}</span><strong>{T.draw}</strong>
          {:else}
            <span>{T.winner}</span>
            <strong>{teams[snap.verdict === 'proposition' ? 0 : 1].name}</strong>
          {/if}
        </div>
      {:else if !snap.votes.before && !snap.votes.after}
        <p class="pending">{T.counting}</p>
      {/if}
      {#if snap.juryResult && snap.juryResult.votes[0] + snap.juryResult.votes[1] > 0}
        {@const jury = snap.juryResult}
        <div class="jury-result enter" aria-label={T.juryVotes}>
          {#each [0, 1] as const as s (s)}
            <div class="side-{s}">
              <strong>{jury.votes[s]}</strong>
              <span>{T.juryCount(jury.votes[s])} · {teams[s].name}</span>
              {#if jury.points}<small>{T.avgPoints(jury.points[s].toFixed(1))}</small>{/if}
            </div>
          {/each}
        </div>
      {/if}
      <div class="tallies enter">
        {#if snap.votes.before}
          <VoteBar tally={snap.votes.before} {teams} label={T.voteBefore} />
        {/if}
        {#if snap.votes.after}
          <VoteBar tally={snap.votes.after} {teams} label={T.voteAfter} />
        {/if}
        {#if shift}
          <p class="shift">
            {T.shift} <span class="side-0">{teams[0].name} {signed(shift.yes)}</span>,
            <span class="side-1">{teams[1].name} {signed(shift.no)}</span>
          </p>
        {/if}
      </div>
    </section>
  {:else if turn}
    <header class="top enter">
      {#if snap.motion}<p class="motion-line"><span>{T.motion}</span> {snap.motion}</p>{/if}
    </header>
    <section class="stage enter">
      {#each [0, 1] as const as side (side)}
        <aside class="roster side-{side}">
          <h2>{teams[side].name}</h2>
          <ol>
            {#each speechesOf(side) as { t, index } (t.id)}
              <li class:done={index < snap.current} class:now={index === snap.current}>
                <span class="num">{(t.slot ?? 0) + 1}</span>
                <span class="who">{speakerName(snap, t)}</span>
                {#if index < snap.current && t.elapsedMs > 0}
                  <span class="used">{formatSecs(Math.round(t.elapsedMs / 1000))}</span>
                {:else if index < snap.current}
                  <Icon name="check" size={18} />
                {/if}
              </li>
            {/each}
          </ol>
        </aside>
      {/each}

      <div class="center side-{turn.side ?? 'none'}">
        {#key turn.id}
          <p class="role enter">{turnRole(snap, turn)}</p>
          <h1 class="speaker enter">{speakerName(snap, turn)}</h1>
        {/key}
        <TimerFace {turn} settings={snap.settings} {elapsed} {running} />
        <div class="poi-slot">
          {#if snap.poi && poiLeft != null && poiLeft > -POI_LINGER_MS}
            <div class="poi" class:late={poiLeft <= 0} role="status">
              <Icon name="mic" size={26} />
              <span>{T.poi(turn.pois, snap.poi.by)}</span>
              <strong>{poiLeft > 0 ? formatSecs(Math.ceil(poiLeft / 1000)) : T.poiOver}</strong>
            </div>
          {:else if turn.kind === 'speech' && turn.pois > 0}
            <p class="poi-count">{T.poiCount} <strong>{turn.pois}</strong></p>
          {/if}
        </div>
      </div>
    </section>
    <footer class="next enter">
      {#if next}
        <span>{T.next}</span>
        <strong class="side-{next.side ?? 'none'}">{speakerName(snap, next)}</strong>
        <span class="muted">{next.kind === 'speech' ? turnRole(snap, next) : KIND_LABEL[next.kind]}</span>
      {:else}
        <span>{T.last}</span>
      {/if}
    </footer>
    {/if}
  {/if}

  {#if soundOn && !audioOk}
    <button class="unlock" onclick={async () => (audioOk = await unlockAudio())}>
      <Icon name="sound" size={18} /> {T.unlock}
    </button>
  {/if}

  {#if !preview}
    <div class="controls">
      <button class="btn icon" onclick={toggleSound} title={soundOn ? T.soundOff : T.soundOn}>
        <Icon name={soundOn ? 'sound' : 'mute'} />
        <span class="visually-hidden">{soundOn ? T.soundOff : T.soundOn}</span>
      </button>
      <button class="btn icon" onclick={cycleTheme} title={THEME_LABEL[theme]}>
        <Icon name="theme" />
        <span class="visually-hidden">{THEME_LABEL[theme]}</span>
      </button>
      <button class="btn icon" onclick={toggleFullscreen} title={`${fullscreen ? T.exitFullscreen : T.fullscreen} (F)`}>
        <Icon name={fullscreen ? 'collapse' : 'expand'} />
        <span class="visually-hidden">{fullscreen ? T.exitFullscreen : T.fullscreen}</span>
      </button>
    </div>
  {/if}
</main>

<style>
  .display {
    position: relative;
    display: flex;
    flex-direction: column;
    min-height: 100vh;
    padding: var(--space-5) var(--space-6);
    gap: var(--space-5);
    overflow: hidden;
  }
  .display.idle {
    cursor: none;
  }
  .loading,
  .pending {
    margin: auto;
    color: var(--text-muted);
    font-size: 1.5rem;
  }
  .offline {
    position: absolute;
    top: 0;
    left: 50%;
    z-index: var(--z-overlay);
    transform: translateX(-50%);
    padding: var(--space-2) var(--space-4);
    border-radius: 0 0 var(--radius-m) var(--radius-m);
    background: var(--danger);
    color: #fff;
    font-weight: 600;
  }
  .kicker {
    font-size: clamp(0.9rem, 1.6vw, 1.3rem);
    font-weight: 650;
    letter-spacing: 0.12em;
    text-transform: uppercase;
    color: var(--text-muted);
  }
  .motion {
    max-width: 28ch;
    font-family: var(--font-serif);
    font-size: clamp(2rem, 5vw, 4.5rem);
    font-weight: 600;
    line-height: 1.1;
    text-wrap: balance;
  }
  .motion.small {
    max-width: 40ch;
    font-size: clamp(1.4rem, 2.8vw, 2.4rem);
  }
  .motion.placeholder {
    color: var(--text-muted);
  }

  .prep {
    display: grid;
    justify-items: center;
    gap: var(--space-1);
    font-size: clamp(0.9rem, 1.4vw, 1.2rem);
    font-weight: 600;
    color: var(--text-muted);
  }
  .prep strong {
    font-family: var(--font-display);
    font-size: clamp(2.6rem, 6vw, 5rem);
    font-weight: 750;
    font-variant-numeric: tabular-nums;
    line-height: 1;
    color: var(--text);
  }
  .prep strong.soon {
    font-size: clamp(1.6rem, 3.5vw, 3rem);
  }

  .lobby,
  .results {
    margin: auto;
    width: min(1400px, 100%);
    display: grid;
    gap: var(--space-6);
    justify-items: center;
    text-align: center;
  }
  .versus {
    display: grid;
    grid-template-columns: minmax(0, 1fr) auto minmax(0, 1fr);
    align-items: center;
    gap: var(--space-6);
    width: 100%;
  }
  .vs {
    font-family: var(--font-serif);
    font-style: italic;
    font-size: clamp(1.6rem, 3vw, 2.8rem);
    color: var(--text-muted);
  }
  .team {
    display: grid;
    justify-items: center;
    gap: var(--space-2);
    padding: var(--space-6) var(--space-5);
    border: 1px solid color-mix(in oklab, var(--side) 25%, var(--border));
    border-radius: var(--radius-l);
    background: color-mix(in oklab, var(--surface) 85%, transparent);
    box-shadow: var(--shadow-raised);
  }
  .team .monogram {
    display: grid;
    place-items: center;
    width: clamp(64px, 6vw, 96px);
    aspect-ratio: 1;
    border-radius: 50%;
    background: var(--side);
    color: var(--surface);
    font-family: var(--font-display);
    font-size: clamp(1.4rem, 2.2vw, 2.1rem);
    font-weight: 750;
  }
  .position {
    font-size: clamp(0.85rem, 1.3vw, 1.1rem);
    font-weight: 700;
    letter-spacing: 0.12em;
    text-transform: uppercase;
    color: var(--side);
  }
  .team h2 {
    font-family: var(--font-display);
    font-size: clamp(1.6rem, 2.8vw, 2.6rem);
    letter-spacing: -0.02em;
    line-height: 1.1;
    margin-bottom: var(--space-2);
  }
  .team ol {
    margin: 0;
    padding: 0;
    list-style: none;
    display: grid;
    gap: var(--space-2);
    text-align: left;
    font-size: clamp(1.1rem, 1.8vw, 1.6rem);
  }
  .team li {
    display: flex;
    align-items: center;
    gap: var(--space-3);
  }

  /* While the room waits, the two side colors roam the lower half and pulse
     in turn, like a tug of war. Each glow is its own layer animated by
     transform and opacity only, so the loop stays on the compositor. */
  .tinted {
    isolation: isolate;
  }
  .tinted::before,
  .tinted::after {
    content: '';
    position: absolute;
    z-index: -1;
    bottom: -70vh;
    left: -60vw;
    width: 120vw;
    height: 140vh;
    background: radial-gradient(closest-side, color-mix(in oklab, var(--prop) 30%, transparent), transparent);
    animation:
      roam 13s ease-in-out infinite alternate,
      pulse 4s ease-in-out infinite alternate;
    pointer-events: none;
  }
  .tinted::after {
    left: auto;
    right: -60vw;
    background: radial-gradient(closest-side, color-mix(in oklab, var(--opp) 30%, transparent), transparent);
    animation-duration: 16s, 4s;
    animation-delay: 0s, -4s;
    --dir: -1;
  }
  @keyframes roam {
    35% {
      transform: translate(calc(var(--dir, 1) * 24vw), -30vh) scale(1.35);
    }
    70% {
      transform: translate(calc(var(--dir, 1) * 8vw), -12vh) scale(1.1);
    }
    to {
      transform: translate(calc(var(--dir, 1) * 30vw), -6vh) scale(1.25);
    }
  }
  @keyframes pulse {
    to {
      opacity: 0.4;
    }
  }
  .toss-screen {
    margin: auto;
    display: grid;
    justify-items: center;
    gap: var(--space-5);
    text-align: center;
  }
  .toss-result {
    display: grid;
    grid-template-columns: 1fr 1fr;
    gap: var(--space-7);
  }
  .toss-result div {
    display: grid;
    gap: var(--space-1);
  }
  .toss-result span {
    font-size: clamp(0.9rem, 1.4vw, 1.2rem);
    font-weight: 700;
    letter-spacing: 0.12em;
    text-transform: uppercase;
    color: var(--side);
  }
  .toss-result strong {
    font-family: var(--font-display);
    font-size: clamp(2rem, 4vw, 3.6rem);
    letter-spacing: -0.02em;
    line-height: 1.1;
  }

  .verdict {
    display: grid;
    gap: var(--space-1);
    padding: var(--space-5) var(--space-8);
    border-radius: var(--radius-l);
    background: var(--side-soft);
  }
  .verdict span {
    font-size: clamp(1rem, 1.8vw, 1.5rem);
    font-weight: 600;
    color: var(--text-muted);
  }
  .verdict strong {
    font-size: clamp(2.5rem, 7vw, 6rem);
    line-height: 1;
    color: var(--side);
  }
  .jury-result {
    display: grid;
    grid-template-columns: 1fr 1fr;
    gap: var(--space-4);
    width: min(1000px, 100%);
  }
  .jury-result div {
    display: grid;
    gap: var(--space-1);
    padding: var(--space-4);
    border-top: 4px solid var(--side);
    border-radius: var(--radius-m);
    background: var(--surface);
    box-shadow: var(--shadow-resting);
  }
  .jury-result strong {
    font-family: var(--font-display);
    font-size: clamp(2.5rem, 5vw, 4.5rem);
    line-height: 1;
    color: var(--side);
    font-variant-numeric: tabular-nums;
  }
  .jury-result span {
    font-size: clamp(1rem, 1.6vw, 1.35rem);
    font-weight: 600;
  }
  .jury-result small {
    font-size: clamp(0.9rem, 1.3vw, 1.1rem);
    color: var(--text-muted);
    font-variant-numeric: tabular-nums;
  }
  .tallies {
    width: min(1000px, 100%);
    display: grid;
    gap: var(--space-5);
    text-align: left;
    font-size: clamp(1rem, 1.6vw, 1.35rem);
  }
  .shift {
    font-weight: 600;
  }
  .shift span {
    color: var(--side);
  }

  .top {
    min-height: 1.5em;
  }
  .motion-line {
    text-align: center;
    font-size: clamp(1rem, 1.9vw, 1.6rem);
    font-weight: 600;
    text-wrap: balance;
  }
  .motion-line span {
    margin-right: var(--space-2);
    color: var(--text-muted);
    font-size: 0.75em;
    letter-spacing: 0.1em;
    text-transform: uppercase;
  }

  .stage {
    flex: 1;
    display: grid;
    grid-template-columns: minmax(180px, 1fr) minmax(0, 3fr) minmax(180px, 1fr);
    gap: var(--space-6);
    align-items: center;
  }
  .roster.side-1 {
    order: 2;
  }
  .center {
    order: 1;
  }
  .roster h2 {
    color: var(--side);
    font-size: clamp(1.1rem, 1.8vw, 1.6rem);
    margin-bottom: var(--space-3);
    padding-bottom: var(--space-2);
    border-bottom: 3px solid var(--side);
  }
  .roster ol {
    margin: 0;
    padding: 0;
    list-style: none;
    display: grid;
    gap: var(--space-2);
  }
  .roster li {
    transition:
      background-color var(--duration-standard) ease,
      color var(--duration-standard) ease;
    display: flex;
    align-items: center;
    gap: var(--space-3);
    padding: var(--space-2) var(--space-3);
    border-radius: var(--radius-m);
    font-size: clamp(0.95rem, 1.5vw, 1.35rem);
    color: var(--text-muted);
  }
  .roster li.done {
    color: var(--text);
  }
  .roster li.now {
    background: var(--side-soft);
    color: var(--text);
    font-weight: 650;
  }
  .num {
    display: grid;
    place-items: center;
    flex: none;
    width: 1.7em;
    height: 1.7em;
    border-radius: 50%;
    border: 2px solid var(--side);
    color: var(--side);
    font-size: 0.85em;
    font-weight: 700;
  }
  .now .num {
    background: var(--side);
    color: var(--surface);
  }
  .who {
    flex: 1;
    min-width: 0;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }
  .used {
    font-variant-numeric: tabular-nums;
    font-size: 0.85em;
    color: var(--text-muted);
  }

  .center {
    display: grid;
    justify-items: center;
    gap: var(--space-3);
    text-align: center;
    min-width: 0;
  }
  .role {
    padding: var(--space-1) var(--space-4);
    border-radius: 999px;
    background: var(--side-soft);
    color: var(--side);
    font-size: clamp(1rem, 1.7vw, 1.5rem);
    font-weight: 650;
  }
  .speaker {
    max-width: 100%;
    font-size: clamp(2rem, 4.6vw, 4.2rem);
    line-height: 1.1;
    overflow-wrap: anywhere;
  }
  .poi-slot {
    min-height: calc(1.45em + 2 * var(--space-3));
    font-size: clamp(1.1rem, 2.2vw, 1.9rem);
  }
  .poi {
    display: flex;
    align-items: center;
    gap: var(--space-3);
    padding: var(--space-3) var(--space-5);
    border-radius: var(--radius-l);
    background: var(--text);
    color: var(--bg);
    font-size: clamp(1.1rem, 2.2vw, 1.9rem);
    font-weight: 600;
    animation: rise 180ms var(--ease-out);
  }
  .poi strong {
    font-variant-numeric: tabular-nums;
  }
  .poi-count {
    padding: var(--space-3) 0;
    color: var(--text-muted);
    font-weight: 550;
  }
  .poi-count strong {
    color: var(--text);
    font-variant-numeric: tabular-nums;
  }
  .poi.late {
    background: var(--danger);
    color: #fff;
  }
  /* The two sides close in on the "vs" when the lobby appears. */
  .versus .team {
    animation: close-in 640ms var(--ease-enter) 120ms backwards;
  }
  .versus .team:last-child {
    --from: 32px;
  }
  .vs {
    animation: fade 400ms ease 420ms backwards;
  }
  @keyframes close-in {
    from {
      opacity: 0;
      transform: translateX(var(--from, -32px));
    }
  }
  /* The verdict is the one moment of the evening worth a pause. */
  .reveal {
    animation: reveal 700ms var(--ease-enter) 250ms backwards;
  }
  @keyframes reveal {
    from {
      opacity: 0;
      transform: scale(0.94);
    }
  }
  @keyframes rise {
    from {
      opacity: 0;
      transform: translateY(8px);
    }
  }

  .next {
    display: flex;
    justify-content: center;
    align-items: baseline;
    gap: var(--space-3);
    font-size: clamp(1rem, 1.6vw, 1.4rem);
    color: var(--text-muted);
  }
  .next strong {
    color: var(--side);
  }
  .muted {
    font-size: 0.85em;
  }

  .unlock {
    position: absolute;
    left: var(--space-5);
    bottom: var(--space-5);
    z-index: var(--z-overlay);
    display: flex;
    align-items: center;
    gap: var(--space-2);
    padding: var(--space-2) var(--space-4);
    border: 0;
    border-radius: 999px;
    background: var(--warn);
    color: #000;
    font-weight: 650;
    cursor: pointer;
  }
  .controls {
    position: absolute;
    right: var(--space-5);
    bottom: var(--space-5);
    z-index: var(--z-overlay);
    display: flex;
    gap: var(--space-2);
    transition: opacity 300ms ease;
  }
  .idle .controls:not(:focus-within) {
    opacity: 0;
    pointer-events: none;
  }

  @media (max-width: 800px) {
    .display {
      padding: var(--space-4) var(--space-4) calc(var(--space-8) + var(--space-7));
    }
    .unlock {
      left: var(--space-4);
      right: var(--space-4);
      bottom: calc(var(--space-5) + var(--space-7));
      justify-content: center;
    }
    .stage {
      grid-template-columns: minmax(0, 1fr) minmax(0, 1fr);
      align-items: start;
    }
    .center {
      grid-column: 1 / -1;
      order: -1;
    }
    .versus,
    .toss-result {
      grid-template-columns: 1fr;
      gap: var(--space-4);
    }
  }
  @media (prefers-reduced-motion: reduce) {
    .poi {
      animation: none;
    }
    .versus .team,
    .reveal {
      animation: fade 400ms ease backwards;
    }
    .tinted::before,
    .tinted::after {
      animation: none;
    }
    .roster li {
      transition: none;
    }
    .controls {
      transition: none;
    }
  }
</style>
