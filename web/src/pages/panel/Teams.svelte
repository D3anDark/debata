<script lang="ts" module>
  // Survive switching panel tabs, which remounts this component.
  let people = $state('')
  let squadCount = $state(2)
  let perTeam = $state(4)
</script>

<script lang="ts">
  import { tick } from 'svelte'
  import Icon from '../../lib/Icon.svelte'
  import { localized } from '../../lib/i18n.svelte'
  import type { Sync } from '../../lib/sync.svelte'
  import { debateStarted, initials, POSITION, sideTeams, sidesDecided, slotLocked } from '../../lib/timing'
  import { run } from '../../lib/toast.svelte'
  import type { Side, Snapshot, Team } from '../../lib/types'

  const T = localized({
    pl: {
      team: (n: number) => `Drużyna ${n}`,
      speaker: (n: number) => `Mówca ${n}`,
      countRange: (max: number) => `Liczba drużyn: od 1 do ${max}.`,
      perTeamRange: (max: number) => `Osób w drużynie: od 1 do ${max}.`,
      tooFew: (k: number) => `Na ${k} drużyn wpisz co najmniej ${k} osób.`,
      tooMany: (k: number, per: number, need: number) =>
        `Za dużo osób: ${k} × ${per} to ${k * per} miejsc. Potrzeba ${need} drużyn albo więcej osób w drużynie.`,
      summary: (k: number, lo: number, hi: number, created: number) =>
        `${k} ${k === 1 ? 'drużyna' : k < 5 ? 'drużyny' : 'drużyn'} ${lo === hi ? `po ${lo}` : `po ${lo} lub ${hi}`} ${hi === 1 ? 'osobie' : 'osoby'}${created > 0 ? `, w tym ${created} nowe` : ''}.`,
      replaceConfirm: (teams: string) => `Nowe składy zastąpią mówców w: ${teams}. Kontynuować?`,
      deleteConfirm: (name: string) => `Usunąć drużynę „${name}”?`,
      positions: 'Stanowiska',
      inDebate: 'Drużyny w debacie',
      reorderHint: 'Przeciągnij mówcę za uchwyt albo użyj strzałek, aby zmienić kolejność wystąpień.',
      swap: 'Zamień strony',
      undecided:
        'Strony nie są jeszcze ustalone. Rzuć monetą w zakładce Prowadzenie, gdzie widać też ekran publiczności, albo ustal je ręcznie: lewa drużyna będzie Propozycją.',
      decideManually: 'Ustal strony ręcznie',
      startedNote:
        'Debata trwa: przypisanie drużyn jest zablokowane. Kolejność zmienisz tylko u mówców, którzy jeszcze nie przemawiali.',
      teamAt: (position: string) => `Drużyna na stanowisku ${position}`,
      editLineup: 'Edytuj skład',
      editLineupOf: (name: string) => `Edytuj skład drużyny ${name}`,
      spoke: 'Już przemawiał',
      grip: (name: string, n: number, total: number) => `Przesuń: ${name}, miejsce ${n} z ${total}. Strzałki góra i dół.`,
      squads: 'Losowanie składów',
      squadsHint:
        'Wpisz osoby, po jednej w linii. Zostaną przetasowane i rozdzielone po równo, w losowej kolejności mówców. Najpierw zapełnią się drużyny w debacie, potem kolejne z listy; brakujące drużyny powstaną same.',
      people: (n: number) => `Osoby (${n})`,
      squadCount: 'Liczba drużyn',
      perTeam: 'Najwięcej osób w drużynie',
      draw: 'Wylosuj składy',
      teams: (n: number) => `Drużyny (${n})`,
      newTeam: 'Nowa drużyna',
      edit: 'Edytuj',
      editName: (name: string) => `Edytuj ${name}`,
      delete: 'Usuń',
      deleteName: (name: string) => `Usuń ${name}`,
      occupied: 'Drużyna zajmuje stanowisko',
      editTeam: 'Edycja drużyny',
      name: 'Nazwa',
      lockedNote: 'Debata trwa: możesz poprawić nazwiska, ale nie liczbę mówców.',
      removeSpeaker: 'Usuń mówcę',
      removeSpeakerN: (n: number) => `Usuń mówcę ${n}`,
      addSpeaker: 'Dodaj mówcę',
      cancel: 'Anuluj',
      save: 'Zapisz',
    },
    en: {
      team: (n: number) => `Team ${n}`,
      speaker: (n: number) => `Speaker ${n}`,
      countRange: (max: number) => `Number of teams: 1 to ${max}.`,
      perTeamRange: (max: number) => `People per team: 1 to ${max}.`,
      tooFew: (k: number) => `For ${k} ${k === 1 ? 'team' : 'teams'} enter at least ${k} ${k === 1 ? 'person' : 'people'}.`,
      tooMany: (k: number, per: number, need: number) =>
        `Too many people: ${k} × ${per} is ${k * per} ${k * per === 1 ? 'place' : 'places'}. You need ${need} teams or more people per team.`,
      summary: (k: number, lo: number, hi: number, created: number) =>
        `${k} ${k === 1 ? 'team' : 'teams'} of ${lo === hi ? lo : `${lo} or ${hi}`} ${hi === 1 ? 'person' : 'people'}${created > 0 ? `, ${created} of them new` : ''}.`,
      replaceConfirm: (teams: string) => `The new lineups will replace the speakers in: ${teams}. Continue?`,
      deleteConfirm: (name: string) => `Delete the team “${name}”?`,
      positions: 'Sides',
      inDebate: 'Teams in the debate',
      reorderHint: 'Drag a speaker by the handle or use the arrow keys to change the speaking order.',
      swap: 'Swap sides',
      undecided:
        'Sides are not decided yet. Toss a coin in the Run tab, where the audience screen is also shown, or set them manually: the left team will be the Proposition.',
      decideManually: 'Set sides manually',
      startedNote:
        'The debate is underway: team assignment is locked. You can only reorder speakers who have not spoken yet.',
      teamAt: (position: string) => `Team on the ${position} side`,
      editLineup: 'Edit lineup',
      editLineupOf: (name: string) => `Edit the lineup of ${name}`,
      spoke: 'Already spoke',
      grip: (name: string, n: number, total: number) => `Move: ${name}, position ${n} of ${total}. Up and down arrows.`,
      squads: 'Lineup draw',
      squadsHint:
        'Enter people, one per line. They will be shuffled and split evenly, in a random speaking order. Teams in the debate fill up first, then the next ones on the list; missing teams are created automatically.',
      people: (n: number) => `People (${n})`,
      squadCount: 'Number of teams',
      perTeam: 'Maximum people per team',
      draw: 'Draw lineups',
      teams: (n: number) => `Teams (${n})`,
      newTeam: 'New team',
      edit: 'Edit',
      editName: (name: string) => `Edit ${name}`,
      delete: 'Delete',
      deleteName: (name: string) => `Delete ${name}`,
      occupied: 'The team holds a side',
      editTeam: 'Edit team',
      name: 'Name',
      lockedNote: 'The debate is underway: you can fix names, but not the number of speakers.',
      removeSpeaker: 'Remove speaker',
      removeSpeakerN: (n: number) => `Remove speaker ${n}`,
      addSpeaker: 'Add speaker',
      cancel: 'Cancel',
      save: 'Save',
    },
  })

  const MAX_SPEAKERS = 6
  const MAX_TEAMS = 32
  const SIDES = [0, 1] as const

  let { snap }: { sync: Sync; snap: Snapshot } = $props()

  const started = $derived(debateStarted(snap))
  const decided = $derived(sidesDecided(snap))
  const slotName = (side: Side) => (decided ? POSITION[side] : T.team(side + 1))
  const teams = $derived(sideTeams(snap))
  const sideOf = (id: number): Side | null => (snap.sides[0] === id ? 0 : snap.sides[1] === id ? 1 : null)

  // Reordered speakers shown until the server's snapshot catches up, so a
  // drop does not flash the old order.
  let pending = $state<{ side: Side; names: string[] } | null>(null)
  $effect(() => {
    void snap.teams
    pending = null
  })
  const shown = (side: Side) => (pending?.side === side ? pending.names : teams[side].speakers)

  async function move(side: Side, from: number, to: number, refocus = false) {
    const names = [...shown(side)]
    names.splice(to, 0, ...names.splice(from, 1))
    pending = { side, names }
    if (refocus) {
      await tick()
      document.querySelector<HTMLElement>(`[data-grip="${side}-${to}"]`)?.focus()
    }
    if (!(await run({ type: 'moveSpeaker', side, from, to }))) pending = null
  }

  interface Drag {
    side: Side
    from: number
    to: number
    startY: number
    dy: number
    step: number
    min: number
    max: number
  }
  let drag = $state<Drag | null>(null)

  /** Slots reachable from `from` without crossing a speech that already began. */
  function range(side: Side, from: number): [number, number] {
    let min = from
    let max = from
    while (min > 0 && !slotLocked(snap, side, min - 1)) min--
    while (max < shown(side).length - 1 && !slotLocked(snap, side, max + 1)) max++
    return [min, max]
  }

  function onGripDown(e: PointerEvent, side: Side, from: number) {
    if (e.button !== 0) return
    const grip = e.currentTarget as HTMLElement
    const row = grip.closest('li')
    const list = row?.parentElement
    if (!row || !list) return
    e.preventDefault()
    grip.setPointerCapture(e.pointerId)
    const [min, max] = range(side, from)
    const step = row.offsetHeight + parseFloat(getComputedStyle(list).rowGap || '0')
    drag = { side, from, to: from, startY: e.clientY, dy: 0, step, min, max }
  }

  function onGripMove(e: PointerEvent) {
    if (!drag) return
    const lo = (drag.min - drag.from) * drag.step
    const hi = (drag.max - drag.from) * drag.step
    drag.dy = Math.min(hi, Math.max(lo, e.clientY - drag.startY))
    drag.to = drag.from + Math.round(drag.dy / drag.step)
  }

  function onGripUp() {
    if (!drag) return
    const { side, from, to } = drag
    drag = null
    if (to !== from) move(side, from, to)
  }

  function onGripKey(e: KeyboardEvent, side: Side, i: number) {
    const to = e.key === 'ArrowUp' ? i - 1 : e.key === 'ArrowDown' ? i + 1 : null
    if (to === null) return
    e.preventDefault()
    const [min, max] = range(side, i)
    if (to >= min && to <= max) move(side, i, to, true)
  }

  function shift(side: Side, i: number): string | undefined {
    if (!drag || drag.side !== side) return undefined
    const { from, to, step, dy } = drag
    if (i === from) return `translateY(${dy}px)`
    if (from < to && i > from && i <= to) return `translateY(${-step}px)`
    if (to < from && i >= to && i < from) return `translateY(${step}px)`
    return undefined
  }

  function assign(e: Event & { currentTarget: HTMLSelectElement }, side: Side) {
    const select = e.currentTarget
    run({ type: 'assignTeam', side, team: Number(select.value) }).then((ok) => {
      if (!ok) select.value = String(snap.sides[side])
    })
  }

  const names = $derived(people.split('\n').map((n) => n.trim()).filter(Boolean))
  const drawError = $derived.by(() => {
    const k = squadCount
    if (!Number.isInteger(k) || k < 1 || k > MAX_TEAMS) return T.countRange(MAX_TEAMS)
    if (!Number.isInteger(perTeam) || perTeam < 1 || perTeam > MAX_SPEAKERS) return T.perTeamRange(MAX_SPEAKERS)
    if (names.length < k) return T.tooFew(k)
    if (names.length > k * perTeam) return T.tooMany(k, perTeam, Math.ceil(names.length / perTeam))
    return ''
  })
  /** The teams a draw fills, in the order the server picks them. */
  const drawTeams = $derived(
    [...snap.sides.map((id) => snap.teams.find((t) => t.id === id)), ...snap.teams.filter((t) => !snap.sides.includes(t.id))]
      .filter((t) => t !== undefined)
      .slice(0, squadCount),
  )
  const drawSummary = $derived.by(() => {
    const k = squadCount
    const lo = Math.floor(names.length / k)
    const hi = Math.ceil(names.length / k)
    return T.summary(k, lo, hi, k - drawTeams.length)
  })
  let drawing = $state(false)
  async function drawSquads() {
    const named = drawTeams.filter((t) => t.speakers.some(Boolean))
    if (named.length && !confirm(T.replaceConfirm(named.map((t) => t.name).join(', ')))) return
    drawing = true
    await run({ type: 'drawSquads', count: squadCount, perTeam, names })
    drawing = false
  }

  let dialog = $state<HTMLDialogElement>()
  let editor = $state<{ id: number | null; name: string; speakers: string[]; locked: boolean } | null>(null)

  function openEditor(team: Team | null) {
    editor = team
      ? { id: team.id, name: team.name, speakers: [...team.speakers], locked: started && sideOf(team.id) !== null }
      : { id: null, name: '', speakers: ['', '', ''], locked: false }
    dialog?.showModal()
  }

  async function saveEditor() {
    if (!editor) return
    const { id, name, speakers } = editor
    if (await run({ type: 'saveTeam', id, name: name.trim(), speakers: speakers.map((s) => s.trim()) })) dialog?.close()
  }

  async function remove(team: Team) {
    if (confirm(T.deleteConfirm(team.name))) await run({ type: 'deleteTeam', id: team.id })
  }
</script>

<div class="teams-page">
  <section class="card board" aria-labelledby="board-title">
    <div class="title-row">
      <div>
        <h2 id="board-title" class="eyebrow">{decided ? T.positions : T.inDebate}</h2>
        <p class="hint">{T.reorderHint}</p>
      </div>
      {#if decided}
        <button class="btn small" disabled={started} onclick={() => run({ type: 'swapSides' })}>
          <Icon name="swap" size={16} /> {T.swap}
        </button>
      {/if}
    </div>
    {#if !decided}
      <div class="note undecided">
        <p>{T.undecided}</p>
        <button class="btn small" onclick={() => run({ type: 'decideSides' })}>{T.decideManually}</button>
      </div>
    {/if}
    {#if started}
      <p class="note">
        <Icon name="lock" size={16} /> {T.startedNote}
      </p>
    {/if}

    <div class="columns">
      {#each SIDES as side (side)}
        {@const team = teams[side]}
        <div class="column side-{decided ? side : 'none'}">
          <div class="column-head">
            <span class="position">{slotName(side)}</span>
            <div class="assign">
              <span class="monogram">{initials(team.name)}</span>
              <label class="grow">
                <span class="visually-hidden">{decided ? T.teamAt(POSITION[side]) : T.team(side + 1)}</span>
                <select class="input team-select" value={snap.sides[side]} disabled={started} onchange={(e) => assign(e, side)}>
                  {#each snap.teams as t (t.id)}
                    <option value={t.id}>{t.name}</option>
                  {/each}
                </select>
              </label>
              <button class="btn icon small ghost" onclick={() => openEditor(team)} title={T.editLineup}>
                <Icon name="edit" size={16} />
                <span class="visually-hidden">{T.editLineupOf(team.name)}</span>
              </button>
            </div>
          </div>
          <ol class="speakers" class:dragging={drag?.side === side}>
            {#each shown(side) as name, i (i)}
              {@const locked = slotLocked(snap, side, i)}
              <li class:lifted={drag?.side === side && drag.from === i} style:transform={shift(side, i)}>
                <span class="num">{i + 1}</span>
                <span class="name" class:empty={!name}>{name || T.speaker(i + 1)}</span>
                {#if locked}
                  <span class="locked" title={T.spoke}>
                    <Icon name="lock" size={16} />
                    <span class="visually-hidden">{T.spoke}</span>
                  </span>
                {:else}
                  <button
                    class="grip"
                    data-grip="{side}-{i}"
                    aria-label={T.grip(name || T.speaker(i + 1), i + 1, shown(side).length)}
                    onpointerdown={(e) => onGripDown(e, side, i)}
                    onpointermove={onGripMove}
                    onpointerup={onGripUp}
                    onpointercancel={() => (drag = null)}
                    onkeydown={(e) => onGripKey(e, side, i)}
                  >
                    <Icon name="grip" size={18} />
                  </button>
                {/if}
              </li>
            {/each}
          </ol>
        </div>
      {/each}
    </div>
  </section>

  <section class="card squads" aria-labelledby="squads-title">
    <h2 id="squads-title" class="eyebrow">{T.squads}</h2>
    <p class="hint">{T.squadsHint}</p>
    <label class="field">
      <span>{T.people(names.length)}</span>
      <textarea class="input" rows="6" bind:value={people} disabled={started}></textarea>
    </label>
    <div class="pick">
      <label class="field">
        <span>{T.squadCount}</span>
        <input class="input" type="number" min="1" max={MAX_TEAMS} bind:value={squadCount} disabled={started} />
      </label>
      <label class="field">
        <span>{T.perTeam}</span>
        <input class="input" type="number" min="1" max={MAX_SPEAKERS} bind:value={perTeam} disabled={started} />
      </label>
    </div>
    {#if names.length}
      <p class="hint" class:error={!!drawError} role={drawError ? 'alert' : undefined}>{drawError || drawSummary}</p>
    {/if}
    <button class="btn large primary" disabled={started || drawing || !!drawError} onclick={drawSquads}>
      <Icon name="swap" /> {T.draw}
    </button>
  </section>

  <section class="card pool" aria-labelledby="pool-title">
    <div class="title-row">
      <h2 id="pool-title" class="eyebrow">{T.teams(snap.teams.length)}</h2>
      <button class="btn small" disabled={snap.teams.length >= MAX_TEAMS} onclick={() => openEditor(null)}>
        <Icon name="plus" size={16} /> {T.newTeam}
      </button>
    </div>
    <ul class="pool-list">
      {#each snap.teams as t (t.id)}
        {@const side = sideOf(t.id)}
        <li class="side-{side ?? 'none'}">
          <span class="monogram">{initials(t.name)}</span>
          <span class="txt">
            <strong>{t.name}</strong>
            <small>{t.speakers.map((s, i) => s || T.speaker(i + 1)).join(', ')}</small>
          </span>
          {#if side !== null}<span class="badge">{slotName(side)}</span>{/if}
          <button class="btn icon small ghost" onclick={() => openEditor(t)} title={T.edit}>
            <Icon name="edit" size={16} />
            <span class="visually-hidden">{T.editName(t.name)}</span>
          </button>
          <button
            class="btn icon small ghost"
            disabled={side !== null}
            onclick={() => remove(t)}
            title={side === null ? T.delete : T.occupied}
          >
            <Icon name="trash" size={16} />
            <span class="visually-hidden">{T.deleteName(t.name)}</span>
          </button>
        </li>
      {/each}
    </ul>
  </section>
</div>

<dialog bind:this={dialog} onclose={() => (editor = null)} aria-labelledby="editor-title">
  {#if editor}
    <form
      onsubmit={(e) => {
        e.preventDefault()
        saveEditor()
      }}
    >
      <h2 id="editor-title">{editor.id === null ? T.newTeam : T.editTeam}</h2>
      <label class="field">
        <span>{T.name}</span>
        <!-- svelte-ignore a11y_autofocus -->
        <input class="input" bind:value={editor.name} maxlength="60" required autofocus />
      </label>
      {#if editor.locked}
        <p class="note">{T.lockedNote}</p>
      {/if}
      <ol class="edit-list">
        {#each editor.speakers as _, i (i)}
          <li>
            <span class="num">{i + 1}</span>
            <label class="grow">
              <span class="visually-hidden">{T.speaker(i + 1)}</span>
              <input class="input" bind:value={editor.speakers[i]} maxlength="60" placeholder={T.speaker(i + 1)} />
            </label>
            <button
              type="button"
              class="btn icon small ghost"
              disabled={editor.locked || editor.speakers.length <= 1}
              onclick={() => editor?.speakers.splice(i, 1)}
              title={T.removeSpeaker}
            >
              <Icon name="close" size={16} />
              <span class="visually-hidden">{T.removeSpeakerN(i + 1)}</span>
            </button>
          </li>
        {/each}
      </ol>
      <button
        type="button"
        class="btn small add"
        disabled={editor.locked || editor.speakers.length >= MAX_SPEAKERS}
        onclick={() => editor?.speakers.push('')}
      >
        <Icon name="plus" size={16} /> {T.addSpeaker}
      </button>
      <div class="dialog-actions">
        <button type="button" class="btn" onclick={() => dialog?.close()}>{T.cancel}</button>
        <button class="btn primary" disabled={!editor.name.trim()}>{T.save}</button>
      </div>
    </form>
  {/if}
</dialog>

<style>
  .teams-page {
    display: grid;
    grid-template-columns: minmax(0, 2fr) minmax(300px, 1fr);
    gap: var(--space-5);
    padding: var(--space-5);
    align-items: start;
    max-width: 1500px;
    width: 100%;
    margin: 0 auto;
  }
  .pool {
    grid-column: 1 / -1;
  }
  .squads textarea {
    resize: vertical;
  }
  .title-row {
    display: flex;
    align-items: flex-start;
    justify-content: space-between;
    gap: var(--space-3);
  }
  .hint {
    margin-top: var(--space-1);
    font-size: 0.85rem;
    color: var(--text-muted);
  }
  .note {
    display: flex;
    align-items: center;
    gap: var(--space-2);
    padding: var(--space-3) var(--space-4);
    border-radius: var(--radius-m);
    background: var(--surface-2);
    font-size: 0.9rem;
  }
  .note.undecided {
    flex-wrap: wrap;
    justify-content: space-between;
  }
  .note.undecided p {
    flex: 1 1 16rem;
  }
  .hint.error {
    color: var(--danger);
  }
  .grow {
    flex: 1;
    min-width: 0;
  }

  .columns {
    display: grid;
    grid-template-columns: 1fr 1fr;
    gap: var(--space-4);
  }
  .column {
    display: grid;
    gap: var(--space-3);
    align-content: start;
    padding: var(--space-4);
    border-radius: var(--radius-m);
    background: linear-gradient(to bottom, var(--side-soft), transparent 70%);
    border: 1px solid color-mix(in oklab, var(--side) 22%, var(--border));
  }
  .column-head {
    display: grid;
    gap: var(--space-2);
  }
  .position {
    font-size: 0.75rem;
    font-weight: 700;
    letter-spacing: 0.08em;
    text-transform: uppercase;
    color: var(--side);
  }
  .assign {
    display: flex;
    align-items: center;
    gap: var(--space-2);
  }
  .team-select {
    font-weight: 650;
  }
  .monogram {
    flex: none;
    display: grid;
    place-items: center;
    width: 36px;
    height: 36px;
    border-radius: 50%;
    background: var(--side);
    color: var(--surface);
    font-family: var(--font-display);
    font-size: 0.8rem;
    font-weight: 750;
  }

  .speakers {
    margin: 0;
    padding: 0;
    list-style: none;
    display: grid;
    gap: var(--space-2);
  }
  .speakers li {
    display: flex;
    align-items: center;
    gap: var(--space-3);
    min-height: 48px;
    padding: 0 var(--space-2) 0 var(--space-3);
    border: 1px solid var(--border);
    border-radius: var(--radius-m);
    background: var(--surface);
    box-shadow: var(--shadow-resting);
  }
  .speakers.dragging li:not(.lifted) {
    transition: transform var(--duration-spring) var(--ease-spring);
  }
  .speakers li.lifted {
    position: relative;
    z-index: var(--z-raised);
    border-color: var(--side);
    box-shadow: var(--shadow-floating);
  }
  .num {
    flex: none;
    width: 1.6em;
    text-align: center;
    font-weight: 700;
    color: var(--side);
    font-variant-numeric: tabular-nums;
  }
  .name {
    flex: 1;
    min-width: 0;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
    font-weight: 560;
  }
  .name.empty {
    color: var(--text-muted);
    font-weight: 400;
  }
  .grip,
  .locked {
    flex: none;
    display: grid;
    place-items: center;
    width: 36px;
    height: 36px;
    border-radius: var(--radius-s);
    color: var(--text-muted);
  }
  .grip {
    border: 0;
    background: transparent;
    cursor: grab;
    touch-action: none;
  }
  .grip:hover {
    background: var(--surface-2);
    color: var(--text);
  }
  .lifted .grip {
    cursor: grabbing;
  }

  .pick {
    display: grid;
    grid-template-columns: 1fr 1fr;
    gap: var(--space-3);
  }

  .pool-list {
    margin: 0;
    padding: 0;
    list-style: none;
    display: grid;
    grid-template-columns: repeat(auto-fill, minmax(320px, 1fr));
    gap: var(--space-3);
  }
  .pool-list li {
    display: flex;
    align-items: center;
    gap: var(--space-3);
    padding: var(--space-3);
    border: 1px solid var(--border);
    border-radius: var(--radius-m);
  }
  .txt {
    flex: 1;
    min-width: 0;
    display: grid;
    line-height: 1.3;
  }
  .txt strong,
  .txt small {
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }
  .txt small {
    color: var(--text-muted);
  }
  .badge {
    flex: none;
    padding: 2px var(--space-2);
    border-radius: var(--radius-pill);
    background: var(--side-soft);
    color: var(--side);
    font-size: 0.75rem;
    font-weight: 650;
  }

  dialog {
    width: min(460px, calc(100% - 2 * var(--space-4)));
    padding: 0;
    border: 1px solid var(--border);
    border-radius: var(--radius-l);
    background: var(--surface);
    color: var(--text);
    box-shadow: var(--shadow-floating);
  }
  dialog::backdrop {
    background: oklch(0% 0 0 / 0.35);
  }
  dialog[open] {
    animation: pop var(--duration-standard) var(--ease-enter);
  }
  dialog form {
    display: grid;
    gap: var(--space-4);
    padding: var(--space-5);
  }
  dialog h2 {
    font-size: 1.15rem;
  }
  .edit-list {
    margin: 0;
    padding: 0;
    list-style: none;
    display: grid;
    gap: var(--space-2);
  }
  .edit-list li {
    display: flex;
    align-items: center;
    gap: var(--space-2);
  }
  .edit-list .num {
    color: var(--text-muted);
  }
  .add {
    justify-self: start;
  }
  .dialog-actions {
    display: flex;
    justify-content: flex-end;
    gap: var(--space-2);
  }
  @keyframes pop {
    from {
      opacity: 0;
      transform: scale(0.97);
    }
  }

  @media (max-width: 960px) {
    .teams-page {
      grid-template-columns: 1fr;
      padding: var(--space-3);
    }
    .columns {
      grid-template-columns: 1fr;
    }
  }
  @media (prefers-reduced-motion: reduce) {
    .speakers.dragging li:not(.lifted) {
      transition: none;
    }
    dialog[open] {
      animation: none;
    }
  }
</style>
