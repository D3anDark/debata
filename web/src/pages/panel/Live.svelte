<script lang="ts">
  import { untrack } from 'svelte'
  import { audioReady, ring, unlockAudio } from '../../lib/bell'
  import { useBells } from '../../lib/bells.svelte'
  import Icon from '../../lib/Icon.svelte'
  import { useNow } from '../../lib/now.svelte'
  import type { Sync } from '../../lib/sync.svelte'
  import TimerFace from '../../lib/TimerFace.svelte'
  import { localized } from '../../lib/i18n.svelte'
  import { debateStarted, formatSecs, KIND_LABEL, phaseOf, POSITION, sideTeams, speakerName, turnRole } from '../../lib/timing'
  import { run, SCREEN_LABEL, showScreen } from '../../lib/toast.svelte'
  import type { Screen, Side, Snapshot, TurnKind } from '../../lib/types'

  const T = localized({
    pl: {
      poiOnlySpeech: 'Informacje zgłasza się tylko w trakcie mowy.',
      poiNotRunning: 'Uruchom czas mowy, aby udzielić informacji.',
      poiProtected: 'Trwa czas chroniony.',
      poiSpeechOver: 'Czas mowy minął.',
      position: (n: number, total: number) => `Wystąpienie ${n} z ${total}`,
      prevTitle: 'Poprzednie wystąpienie (←)',
      prev: 'Poprzedni',
      space: 'Spacja',
      pause: 'Pauza',
      resume: 'Wznów',
      start: 'Start',
      nextTitle: 'Następne wystąpienie (→)',
      next: 'Następny',
      minus10: 'Zabierz mówcy 10 sekund',
      plus10: 'Daj mówcy 10 sekund więcej',
      resetTime: 'Zeruj czas',
      bellTitle: 'Dzwonek na tym urządzeniu',
      bell: 'Dzwonek tutaj',
      poi: 'Informacja',
      poiTimeUp: 'czas minął',
      end: 'Zakończ',
      poiBy: 'Zgłasza',
      noName: 'bez nazwiska',
      speaker: (n: number) => `Mówca ${n}`,
      acceptPoi: 'Udziel informacji',
      poisInSpeech: (n: number) => `Informacje w tej mowie: ${n}`,
      extra: 'Dodatkowe wystąpienie',
      side: 'Strona',
      who: 'Kto',
      someoneElse: 'inna osoba…',
      nameOptional: 'Imię i nazwisko (opcjonalnie)',
      name: 'Imię i nazwisko',
      cancel: 'Anuluj',
      addAndGo: 'Dodaj i przejdź',
      screen: 'Ekran dla publiczności',
      screenGroup: 'Co pokazuje ekran',
      preview: 'Podgląd ekranu publiczności',
      prep: 'Czas na przygotowanie',
      untilStart: (at: string | null | undefined) => ` do rozpoczęcia${at ? ` o ${at}` : ''}`,
      prepOver: 'Czas minął, można zaczynać.',
      removeCountdown: 'Usuń odliczanie',
      show: 'Pokaż',
      prepHint: (lobby: string) => `Odliczanie pojawi się pod tezą na ekranie „${lobby}”. Start pierwszej mowy je usuwa.`,
      prepGroup: 'Sposób ustalenia startu',
      startAtClock: 'Start o godzinie',
      minutes: 'Minuty',
      clock: 'Godzina',
      startCountdown: 'Rozpocznij odliczanie',
      toss: 'Losowanie stron',
      tossHint: 'Moneta zdecyduje, która drużyna będzie Propozycją. Rzut od razu pojawi się na ekranie powyżej.',
      team: (n: number) => `Drużyna ${n}`,
      tossAgain: 'Rzuć ponownie',
      tossCoin: 'Rzuć monetą',
      backToLobby: 'Wróć do tezy i składów',
      showResult: 'Pokaż wynik',
      order: 'Kolejność wystąpień',
      pois: (n: number) => ` · informacje: ${n}`,
      removeTitle: 'Usuń to wystąpienie',
      remove: (name: string) => `Usuń wystąpienie: ${name}`,
      shortcuts: 'Skróty:',
      startPause: 'start/pauza,',
      prevNext: 'poprzedni/następny,',
      poiKey: 'informacja,',
      poiEndKey: 'koniec informacji',
    },
    en: {
      poiOnlySpeech: 'Points of information are only offered during a speech.',
      poiNotRunning: 'Start the speech clock to accept a point of information.',
      poiProtected: 'Protected time is running.',
      poiSpeechOver: 'The speech time is over.',
      position: (n: number, total: number) => `Turn ${n} of ${total}`,
      prevTitle: 'Previous turn (←)',
      prev: 'Previous',
      space: 'Space',
      pause: 'Pause',
      resume: 'Resume',
      start: 'Start',
      nextTitle: 'Next turn (→)',
      next: 'Next',
      minus10: 'Take 10 seconds from the speaker',
      plus10: 'Give the speaker 10 more seconds',
      resetTime: 'Reset time',
      bellTitle: 'Bell on this device',
      bell: 'Bell here',
      poi: 'Point of information',
      poiTimeUp: 'time is up',
      end: 'End',
      poiBy: 'Offered by',
      noName: 'no name',
      speaker: (n: number) => `Speaker ${n}`,
      acceptPoi: 'Accept POI',
      poisInSpeech: (n: number) => `Points of information in this speech: ${n}`,
      extra: 'Extra turn',
      side: 'Side',
      who: 'Who',
      someoneElse: 'someone else…',
      nameOptional: 'Full name (optional)',
      name: 'Full name',
      cancel: 'Cancel',
      addAndGo: 'Add and go to it',
      screen: 'Audience screen',
      screenGroup: 'What the screen shows',
      preview: 'Audience screen preview',
      prep: 'Preparation time',
      untilStart: (at: string | null | undefined) => ` until start${at ? ` at ${at}` : ''}`,
      prepOver: 'Time is up, you can begin.',
      removeCountdown: 'Remove countdown',
      show: 'Show',
      prepHint: (lobby: string) =>
        `The countdown appears under the motion on the “${lobby}” screen. Starting the first speech removes it.`,
      prepGroup: 'How to set the start',
      startAtClock: 'Start at a set time',
      minutes: 'Minutes',
      clock: 'Time',
      startCountdown: 'Start countdown',
      toss: 'Side draw',
      tossHint: 'A coin decides which team will be the Proposition. The toss appears on the screen above right away.',
      team: (n: number) => `Team ${n}`,
      tossAgain: 'Toss again',
      tossCoin: 'Toss the coin',
      backToLobby: 'Back to motion and teams',
      showResult: 'Show result',
      order: 'Running order',
      pois: (n: number) => ` · POIs: ${n}`,
      removeTitle: 'Remove this turn',
      remove: (name: string) => `Remove turn: ${name}`,
      shortcuts: 'Shortcuts:',
      startPause: 'start/pause,',
      prevNext: 'previous/next,',
      poiKey: 'point of information,',
      poiEndKey: 'end point of information',
    },
  })

  type Extra = Exclude<TurnKind, 'speech'>
  const OTHER = '\u0000other'
  const SCREENS: Screen[] = ['lobby', 'toss', 'speech', 'results']
  /** Logical size the preview renders the public screen at before scaling it down. */
  const PREVIEW_W = 1280
  const PREVIEW_H = 720

  let { sync, snap }: { sync: Sync; snap: Snapshot } = $props()
  const teams = $derived(sideTeams(snap))
  let previewW = $state(0)

  const started = $derived(debateStarted(snap))
  let pick = $state<[number, number]>(untrack(() => [snap.sides[0], snap.sides[1]]))
  const pickValid = $derived(pick[0] !== pick[1] && pick.every((id) => snap.teams.some((t) => t.id === id)))
  let tossing = $state(false)
  async function toss() {
    tossing = true
    await run({ type: 'coinToss', teams: pick })
    tossing = false
  }

  const turn = $derived(snap.turns[snap.current])
  const running = $derived(snap.live.running)
  const now = useNow(() => running || snap.live.poiElapsedMs != null || snap.live.prepLeftMs != null)
  const prepLeft = $derived(sync.prepLeftAt(now.value))
  let prepBy = $state<'minutes' | 'clock'>('minutes')
  let prepMinutes = $state(15)
  let prepClock = $state('')
  const prepValid = $derived(
    prepBy === 'minutes' ? Number.isInteger(prepMinutes) && prepMinutes >= 1 && prepMinutes <= 720 : /^\d{2}:\d{2}$/.test(prepClock),
  )
  function startPrep() {
    if (!prepValid) return
    if (prepBy === 'minutes') return run({ type: 'startPrep', secs: prepMinutes * 60 })
    const at = new Date()
    at.setHours(Number(prepClock.slice(0, 2)), Number(prepClock.slice(3)), 0, 0)
    // A time already past today means tomorrow, as when setting an alarm.
    if (at.getTime() <= Date.now()) at.setDate(at.getDate() + 1)
    const secs = Math.max(1, Math.round((at.getTime() - Date.now()) / 1000))
    run({ type: 'startPrep', secs, startAt: prepClock })
  }
  const elapsed = $derived(sync.elapsedAt(now.value))
  const phase = $derived(phaseOf(turn, snap.settings, elapsed, running))
  const poiElapsed = $derived(sync.poiElapsedAt(now.value))
  const isFirst = $derived(snap.current === 0)
  const isLast = $derived(snap.current === snap.turns.length - 1)

  const poiBlocked = $derived.by(() => {
    if (turn.kind !== 'speech') return T.poiOnlySpeech
    if (!running) return T.poiNotRunning
    if (phase === 'protected' || phase === 'closing') return T.poiProtected
    if (phase === 'over' || phase === 'cut') return T.poiSpeechOver
    return null
  })
  const poiSide = $derived<Side | null>(turn.side === null ? null : ((1 - turn.side) as Side))
  let poiBy = $state('')

  /** The speech an ad vocem or reply refers to, by the same rule the server uses to place it. */
  const lastSpeech = $derived.by(() => {
    const untouched = snap.current > 0 && !running && turn.elapsedMs === 0 && elapsed === 0
    for (let i = untouched ? snap.current - 1 : snap.current; i >= 0; i--) {
      if (snap.turns[i].kind === 'speech') return snap.turns[i]
    }
    return undefined
  })

  const adVocemUsed = $derived(
    [0, 1].map((s) => snap.turns.filter((t) => t.kind === 'adVocem' && t.side === s).length),
  )
  const limit = $derived(snap.settings.adVocemLimit)

  let form = $state<{ kind: Extra; side: Side | null; who: string; other: string } | null>(null)

  function openForm(kind: Extra) {
    const ref = lastSpeech?.side ?? 0
    const side: Side | null = kind === 'floor' ? null : kind === 'adVocem' ? ((1 - ref) as Side) : ref
    const who = kind === 'reply' && lastSpeech ? speakerName(snap, lastSpeech) : ''
    form = { kind, side, who, other: '' }
  }

  async function submitForm() {
    if (!form) return
    const speaker = form.who === OTHER ? form.other.trim() : form.who
    const ok = await run({ type: 'insert', kind: form.kind, side: form.side, speaker })
    if (ok) form = null
  }

  let panelSound = $state(localStorage.getItem('debata.panelSound') === 'on')
  useBells(
    () => ({ turn, settings: snap.settings, elapsed, running }),
    () => panelSound,
  )
  async function togglePanelSound() {
    panelSound = !panelSound
    localStorage.setItem('debata.panelSound', panelSound ? 'on' : 'off')
    if (panelSound && (audioReady() || (await unlockAudio()))) ring(1)
  }

  const toggle = () => run({ type: running ? 'pause' : 'start' })
  const goto = (index: number) => run({ type: 'goto', index })
  const startPoi = () => {
    if (!poiBlocked) run({ type: 'poiStart', by: poiBy })
  }

  function onKey(e: KeyboardEvent) {
    if (e.ctrlKey || e.metaKey || e.altKey || e.repeat) return
    const el = e.target as HTMLElement
    if (el.closest('input, textarea, select, [contenteditable]')) return
    const onControl = el.closest('button, a') !== null
    switch (e.key) {
      case ' ':
        if (onControl) return
        e.preventDefault()
        toggle()
        break
      case 'ArrowRight':
        if (!isLast) goto(snap.current + 1)
        break
      case 'ArrowLeft':
        if (!isFirst) goto(snap.current - 1)
        break
      case 'i':
      case 'I':
        startPoi()
        break
      case 'e':
      case 'E':
        if (snap.poi) run({ type: 'poiEnd' })
        break
      default:
        return
    }
  }
</script>

<svelte:window onkeydown={onKey} />

<div class="live">
  <section class="card current side-{turn.side ?? 'none'}" aria-labelledby="current-speaker">
    <div class="head">
      <p class="role">{turnRole(snap, turn)}</p>
      <p class="pos">{T.position(snap.current + 1, snap.turns.length)}</p>
    </div>
    <h1 id="current-speaker">{speakerName(snap, turn)}</h1>

    <TimerFace {turn} settings={snap.settings} {elapsed} {running} compact />

    <div class="main-controls">
      <button class="btn large" disabled={isFirst} onclick={() => goto(snap.current - 1)} title={T.prevTitle}>
        <Icon name="prev" /> {T.prev}
      </button>
      <button class="btn large primary start" onclick={toggle} title={T.space}>
        <Icon name={running ? 'pause' : 'play'} />
        {running ? T.pause : elapsed > 0 ? T.resume : T.start}
        <kbd>{T.space}</kbd>
      </button>
      <button class="btn large" disabled={isLast} onclick={() => goto(snap.current + 1)} title={T.nextTitle}>
        {T.next} <Icon name="next" />
      </button>
    </div>
    <div class="sub-controls">
      <button class="btn small" onclick={() => run({ type: 'addTime', secs: -10 })} title={T.minus10}>−10 s</button>
      <button class="btn small" onclick={() => run({ type: 'addTime', secs: 10 })} title={T.plus10}>+10 s</button>
      <button class="btn small" disabled={elapsed === 0} onclick={() => run({ type: 'resetTimer' })}>
        <Icon name="reset" size={16} /> {T.resetTime}
      </button>
      <button class="btn small" onclick={togglePanelSound} aria-pressed={panelSound} title={T.bellTitle}>
        <Icon name={panelSound ? 'sound' : 'mute'} size={16} /> {T.bell}
      </button>
    </div>

    {#if turn.kind === 'speech'}
      <div class="block">
        <h2>{T.poi}</h2>
        {#if snap.poi}
          {@const left = poiElapsed == null ? 0 : snap.settings.poiSecs * 1000 - poiElapsed}
          <div class="poi-active" class:late={left <= 0}>
            <span>
              {snap.poi.by || T.poi}:
              <strong>{left > 0 ? formatSecs(Math.ceil(left / 1000)) : T.poiTimeUp}</strong>
            </span>
            <button class="btn small" onclick={() => run({ type: 'poiEnd' })}>{T.end} <kbd>E</kbd></button>
          </div>
        {:else}
          <div class="row">
            <label class="field grow">
              <span>{T.poiBy}</span>
              <select class="input" bind:value={poiBy}>
                <option value="">{T.noName}</option>
                {#if poiSide !== null}
                  {#each teams[poiSide].speakers as name, i (i)}
                    <option value={name || T.speaker(i + 1)}>{name || T.speaker(i + 1)}</option>
                  {/each}
                {/if}
              </select>
            </label>
            <button class="btn" disabled={!!poiBlocked} onclick={startPoi}>
              {T.acceptPoi} <kbd>I</kbd>
            </button>
          </div>
          {#if poiBlocked}<p class="hint">{poiBlocked}</p>{/if}
        {/if}
        {#if turn.pois > 0}<p class="hint">{T.poisInSpeech(turn.pois)}</p>{/if}
      </div>
    {/if}

    <div class="block">
      <h2>{T.extra}</h2>
      {#if form}
        <form
          class="insert"
          onsubmit={(e) => {
            e.preventDefault()
            submitForm()
          }}
        >
          <p class="form-title">{KIND_LABEL[form.kind]}</p>
          {#if form.kind !== 'floor'}
            <fieldset class="sides">
              <legend class="visually-hidden">{T.side}</legend>
              {#each [0, 1] as const as s (s)}
                <label class="side-{s}">
                  <input type="radio" name="side" value={s} bind:group={form.side} onchange={() => form && (form.who = '')} />
                  {teams[s].name}
                  {#if form.kind === 'adVocem' && limit > 0}<small>({adVocemUsed[s]}/{limit})</small>{/if}
                </label>
              {/each}
            </fieldset>
          {/if}
          <div class="row">
            <label class="field grow">
              <span>{T.who}</span>
              {#if form.side !== null}
                <select class="input" bind:value={form.who}>
                  <option value="">{T.noName}</option>
                  {#each teams[form.side].speakers as name, i (i)}
                    <option value={name || T.speaker(i + 1)}>{name || T.speaker(i + 1)}</option>
                  {/each}
                  <option value={OTHER}>{T.someoneElse}</option>
                </select>
              {:else}
                <input class="input" bind:value={form.other} placeholder={T.nameOptional} maxlength="60" />
              {/if}
            </label>
            {#if form.side !== null && form.who === OTHER}
              <label class="field grow">
                <span>{T.name}</span>
                <input class="input" bind:value={form.other} maxlength="60" />
              </label>
            {/if}
          </div>
          <div class="row end">
            <button type="button" class="btn" onclick={() => (form = null)}>{T.cancel}</button>
            <button class="btn primary">{T.addAndGo}</button>
          </div>
        </form>
      {:else}
        <div class="row">
          <button class="btn" onclick={() => openForm('adVocem')}>{KIND_LABEL.adVocem}</button>
          <button class="btn" onclick={() => openForm('reply')}>{KIND_LABEL.reply}</button>
          <button class="btn" onclick={() => openForm('floor')}>{KIND_LABEL.floor}</button>
        </div>
        <p class="hint">
          Ad vocem: {teams[0].name} {adVocemUsed[0]}{limit ? `/${limit}` : ''},
          {teams[1].name} {adVocemUsed[1]}{limit ? `/${limit}` : ''}
        </p>
      {/if}
    </div>
  </section>

  <div class="aside">
    <section class="card screen" aria-labelledby="screen-title">
      <h2 id="screen-title">{T.screen}</h2>
      <div class="segmented" role="radiogroup" aria-label={T.screenGroup}>
        {#each SCREENS as s (s)}
          <button role="radio" aria-checked={snap.screen === s} onclick={() => showScreen(snap.screen, s)}>
            {SCREEN_LABEL[s]}
          </button>
        {/each}
      </div>
      <div class="preview" bind:clientWidth={previewW}>
        <iframe
          src="#/d/{sync.room}/ekran?podglad"
          title={T.preview}
          tabindex="-1"
          width={PREVIEW_W}
          height={PREVIEW_H}
          style:transform="scale({previewW / PREVIEW_W})"
        ></iframe>
      </div>
    </section>

    {#if !started}
      <section class="card toss" aria-labelledby="prep-title">
        <h2 id="prep-title">{T.prep}</h2>
        {#if prepLeft !== null}
          <p class="prep-left">
            {#if prepLeft > 0}<strong>{formatSecs(Math.ceil(prepLeft / 1000))}</strong>{T.untilStart(snap.prepStartAt)}{:else}{T.prepOver}{/if}
          </p>
          <div class="row">
            <button class="btn grow" onclick={() => run({ type: 'stopPrep' })}>{T.removeCountdown}</button>
            {#if snap.screen !== 'lobby'}
              <button class="btn" onclick={() => showScreen(snap.screen, 'lobby')}>{T.show}</button>
            {/if}
          </div>
        {:else}
          <p class="hint">{T.prepHint(SCREEN_LABEL.lobby)}</p>
          <div class="segmented" role="radiogroup" aria-label={T.prepGroup}>
            <button role="radio" aria-checked={prepBy === 'minutes'} onclick={() => (prepBy = 'minutes')}>{T.prep}</button>
            <button role="radio" aria-checked={prepBy === 'clock'} onclick={() => (prepBy = 'clock')}>{T.startAtClock}</button>
          </div>
          <form
            class="row"
            onsubmit={(e) => {
              e.preventDefault()
              startPrep()
            }}
          >
            {#if prepBy === 'minutes'}
              <label class="field minutes">
                <span>{T.minutes}</span>
                <input class="input" type="number" min="1" max="720" step="1" bind:value={prepMinutes} />
              </label>
            {:else}
              <label class="field minutes">
                <span>{T.clock}</span>
                <input class="input" type="time" required bind:value={prepClock} />
              </label>
            {/if}
            <button class="btn primary grow" disabled={!prepValid}>{T.startCountdown}</button>
          </form>
        {/if}
      </section>

      <section class="card toss" aria-labelledby="toss-title">
        <h2 id="toss-title">{T.toss}</h2>
        {#if snap.toss}
          <p class="result">
            <strong class="side-0">{snap.toss.names[0]}</strong>: {POSITION[0]},
            <strong class="side-1">{snap.toss.names[1]}</strong>: {POSITION[1]}
          </p>
        {:else}
          <p class="hint">{T.tossHint}</p>
        {/if}
        <div class="pick">
          {#each [0, 1] as const as k (k)}
            <label class="field">
              <span class="visually-hidden">{T.team(k + 1)}</span>
              <select class="input" bind:value={pick[k]}>
                {#each snap.teams as t (t.id)}
                  <option value={t.id}>{t.name}</option>
                {/each}
              </select>
            </label>
          {/each}
        </div>
        <div class="row">
          <button class="btn primary grow" disabled={!pickValid || tossing} onclick={toss}>
            <Icon name="coin" size={18} /> {snap.toss ? T.tossAgain : T.tossCoin}
          </button>
          {#if snap.toss}
            {#if snap.screen === 'toss'}
              <button class="btn" onclick={() => showScreen(snap.screen, 'lobby')}>{T.backToLobby}</button>
            {:else}
              <button class="btn" onclick={() => showScreen(snap.screen, 'toss')}>{T.showResult}</button>
            {/if}
          {/if}
        </div>
      </section>
    {/if}

    <section class="card order" aria-labelledby="order-title">
      <h2 id="order-title">{T.order}</h2>
      <ol>
        {#each snap.turns as t, i (t.id)}
          {@const isNow = i === snap.current}
          {@const used = isNow ? elapsed : t.elapsedMs}
          {@const over = used > t.durationSecs * 1000}
          <li class="side-{t.side ?? 'none'}" class:now={isNow} class:done={i < snap.current}>
            <button class="turn" onclick={() => goto(i)} aria-current={isNow ? 'step' : undefined}>
              <span class="idx">{i + 1}</span>
              <span class="txt">
                <span class="name">{speakerName(snap, t)}</span>
                <span class="meta">{turnRole(snap, t)}{t.pois ? T.pois(t.pois) : ''}</span>
              </span>
              <span class="time" class:over>
                {used > 0 ? `${formatSecs(Math.round(used / 1000))} / ` : ''}{formatSecs(t.durationSecs)}
              </span>
            </button>
            {#if t.kind !== 'speech'}
              <button
                class="btn icon small remove"
                disabled={isNow && running}
                onclick={() => run({ type: 'removeTurn', id: t.id })}
                title={T.removeTitle}
              >
                <Icon name="trash" size={16} />
                <span class="visually-hidden">{T.remove(speakerName(snap, t))}</span>
              </button>
            {/if}
          </li>
        {/each}
      </ol>
      <p class="hint keys">
        {T.shortcuts} <kbd>{T.space}</kbd> {T.startPause} <kbd class="arrow">←</kbd> <kbd class="arrow">→</kbd> {T.prevNext}
        <kbd>I</kbd> {T.poiKey} <kbd>E</kbd> {T.poiEndKey}
      </p>
    </section>
  </div>
</div>

<style>
  .live {
    display: grid;
    grid-template-columns: minmax(0, 1.5fr) minmax(320px, 1fr);
    gap: var(--space-5);
    padding: var(--space-5);
    align-items: start;
    max-width: 1500px;
    width: 100%;
    margin: 0 auto;
  }
  .current {
    display: grid;
    gap: var(--space-4);
    border-top: 5px solid var(--side);
  }
  .head {
    display: flex;
    justify-content: space-between;
    align-items: center;
    gap: var(--space-3);
    flex-wrap: wrap;
  }
  .role {
    padding: 2px var(--space-3);
    border-radius: 999px;
    background: var(--side-soft);
    color: var(--side);
    font-weight: 650;
  }
  .pos {
    color: var(--text-muted);
    font-size: 0.9rem;
  }
  h1 {
    font-size: clamp(1.6rem, 3vw, 2.4rem);
    line-height: 1.15;
    overflow-wrap: anywhere;
  }
  h2 {
    font-size: 0.8rem;
    font-weight: 650;
    letter-spacing: 0.08em;
    text-transform: uppercase;
    color: var(--text-muted);
  }
  .main-controls {
    display: grid;
    grid-template-columns: 1fr 1.4fr 1fr;
    gap: var(--space-3);
  }
  .start kbd {
    margin-left: var(--space-1);
  }
  .sub-controls {
    display: flex;
    flex-wrap: wrap;
    gap: var(--space-2);
    justify-content: center;
  }
  .sub-controls [aria-pressed='true'] {
    background: var(--surface-2);
    border-color: var(--text-muted);
  }
  .block {
    display: grid;
    gap: var(--space-3);
    padding-top: var(--space-4);
    border-top: 1px solid var(--border);
  }
  .row {
    display: flex;
    flex-wrap: wrap;
    align-items: end;
    gap: var(--space-3);
  }
  .row.end {
    justify-content: flex-end;
  }
  .grow {
    flex: 1 1 12rem;
    min-width: 0;
  }
  .screen .segmented {
    display: grid;
    grid-template-columns: 1fr 1fr;
  }
  .screen .segmented button {
    white-space: nowrap;
  }
  .toss {
    display: grid;
    gap: var(--space-3);
  }
  .prep-left {
    color: var(--text-muted);
  }
  .prep-left strong {
    font-family: var(--font-display);
    font-size: 1.75rem;
    font-variant-numeric: tabular-nums;
    color: var(--text);
  }
  .minutes {
    width: 8rem;
  }
  .result strong {
    color: var(--side);
  }
  .pick {
    display: grid;
    grid-template-columns: 1fr 1fr;
    gap: var(--space-3);
  }
  .preview {
    aspect-ratio: 16 / 9;
    overflow: hidden;
    border: 1px solid var(--border);
    border-radius: var(--radius-m);
  }
  .preview iframe {
    display: block;
    border: 0;
    transform-origin: 0 0;
    pointer-events: none;
  }
  .hint {
    font-size: 0.875rem;
    color: var(--text-muted);
  }
  .poi-active {
    display: flex;
    justify-content: space-between;
    align-items: center;
    gap: var(--space-3);
    padding: var(--space-3) var(--space-4);
    border-radius: var(--radius-m);
    background: var(--surface-2);
    font-variant-numeric: tabular-nums;
  }
  .poi-active.late {
    background: var(--danger-soft);
    color: var(--danger);
  }
  .insert {
    display: grid;
    gap: var(--space-3);
    padding: var(--space-4);
    border-radius: var(--radius-m);
    background: var(--surface-2);
  }
  .form-title {
    font-weight: 650;
  }
  .sides {
    display: flex;
    gap: var(--space-2);
    margin: 0;
    padding: 0;
    border: 0;
  }
  .sides label {
    flex: 1;
    display: flex;
    align-items: center;
    gap: var(--space-2);
    padding: var(--space-2) var(--space-3);
    border: 2px solid var(--border);
    border-radius: var(--radius-m);
    background: var(--surface);
    cursor: pointer;
    font-weight: 600;
  }
  .sides label:has(input:checked) {
    border-color: var(--side);
    background: var(--side-soft);
  }
  .sides input {
    accent-color: var(--side);
  }
  .sides small {
    color: var(--text-muted);
    font-weight: 400;
  }

  .aside {
    position: sticky;
    top: 84px;
    display: flex;
    flex-direction: column;
    gap: var(--space-5);
    max-height: calc(100vh - 104px);
    overflow-y: auto;
  }
  .screen {
    display: grid;
    gap: var(--space-3);
  }
  .order {
    display: grid;
    align-content: start;
    gap: var(--space-3);
    min-height: 16rem;
    overflow: auto;
  }
  .order ol {
    margin: 0;
    padding: 0;
    list-style: none;
    display: grid;
    gap: var(--space-1);
  }
  .order li {
    display: flex;
    align-items: center;
    gap: var(--space-1);
    border-radius: var(--radius-m);
  }
  .order li.now {
    background: var(--side-soft);
  }
  .turn {
    flex: 1;
    min-width: 0;
    display: flex;
    align-items: center;
    gap: var(--space-3);
    padding: var(--space-2) var(--space-3);
    border: 0;
    border-radius: var(--radius-m);
    background: transparent;
    text-align: left;
    cursor: pointer;
  }
  .order li:not(.now) .turn:hover {
    background: var(--surface-2);
  }
  .idx {
    display: grid;
    place-items: center;
    flex: none;
    width: 28px;
    height: 28px;
    border-radius: 50%;
    border: 2px solid var(--side);
    color: var(--side);
    font-size: 0.8rem;
    font-weight: 700;
  }
  .now .idx {
    background: var(--side);
    color: var(--surface);
  }
  .done .idx {
    opacity: 0.6;
  }
  .txt {
    flex: 1;
    min-width: 0;
    display: grid;
  }
  .name {
    font-weight: 600;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }
  .meta {
    font-size: 0.8rem;
    color: var(--text-muted);
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }
  .time {
    flex: none;
    font-size: 0.85rem;
    font-variant-numeric: tabular-nums;
    color: var(--text-muted);
  }
  .time.over {
    color: var(--danger);
    font-weight: 600;
  }
  .remove {
    width: 32px;
    flex: none;
  }
  .keys {
    padding-top: var(--space-3);
    border-top: 1px solid var(--border);
    line-height: 1.9;
  }

  @media (max-width: 960px) {
    .live {
      grid-template-columns: 1fr;
      padding: var(--space-3);
    }
    .aside {
      position: static;
      max-height: none;
    }
  }
  @media (max-width: 560px) {
    .main-controls {
      grid-template-columns: 1fr 1fr;
    }
    .main-controls .start {
      grid-column: 1 / -1;
      order: -1;
    }
  }
</style>
