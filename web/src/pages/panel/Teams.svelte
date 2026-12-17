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
      inDebate: 'W debacie',
      bench: 'Pozostałe drużyny',
      teamHint: 'Drużynę przeciągniesz za belkę u góry karty na drużynę w debacie, aby je zamienić.',
      teamGrip: (name: string) => `Przeciągnij drużynę ${name} na miejsce innej drużyny`,
      reorderHint: 'Przeciągnij mówcę za uchwyt albo użyj strzałek góra i dół, aby zmienić kolejność wystąpień.',
      transferHint: 'Przeciągnięcie do innej drużyny (albo strzałka w lewo lub prawo) przenosi mówcę.',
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
      grip: (name: string, n: number, total: number) => `Przesuń: ${name}, miejsce ${n} z ${total}. Strzałki góra i dół, lewo i prawo do sąsiedniej drużyny.`,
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
      inDebate: 'In the debate',
      bench: 'Other teams',
      teamHint: 'Drag a team by the bar at the top of its card onto a team in the debate to swap them.',
      teamGrip: (name: string) => `Drag ${name} onto another team's place`,
      reorderHint: 'Drag a speaker by the handle or use the up and down arrows to change the speaking order.',
      transferHint: 'Dropping on another team (or the left or right arrow) moves the speaker there.',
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
      grip: (name: string, n: number, total: number) => `Move: ${name}, position ${n} of ${total}. Up and down arrows, left and right to the next team.`,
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

  const bench = $derived(snap.teams.filter((t) => sideOf(t.id) === null))
  /** Teams in display order: the two sides, then the rest. Left and right arrows walk it. */
  const order = $derived([...snap.sides, ...bench.map((t) => t.id)])
  const byId = (id: number) => snap.teams.find((t) => t.id === id)

  // Moved speakers shown until the server's snapshot catches up, so a drop
  // does not flash the old lineup.
  let pending = $state<Record<number, string[]> | null>(null)
  $effect(() => {
    void snap.teams
    pending = null
  })
  const shown = (id: number) => pending?.[id] ?? byId(id)?.speakers ?? []
  /** Whether a speaker can leave `src` for another team `dst`. */
  const canTransfer = (src: number, dst: number) =>
    src !== dst &&
    !(started && (sideOf(src) !== null || sideOf(dst) !== null)) &&
    shown(src).length > 1 &&
    shown(dst).length < MAX_SPEAKERS
  const locked = (id: number, i: number) => {
    const side = sideOf(id)
    return side !== null && slotLocked(snap, side, i)
  }

  async function focusGrip(id: number, i: number) {
    await tick()
    document.querySelector<HTMLElement>(`[data-grip="${id}-${i}"]`)?.focus()
  }

  /** Moves a speaker within a team or into another one. */
  async function move(src: number, from: number, dst: number, to: number, refocus = false) {
    const out = [...shown(src)]
    const speaker = out.splice(from, 1)
    const into = src === dst ? out : [...shown(dst)]
    into.splice(to, 0, ...speaker)
    pending = { [src]: out, [dst]: into }
    if (refocus) focusGrip(dst, to)
    const side = sideOf(src)
    const action =
      src === dst && side !== null
        ? ({ type: 'moveSpeaker', side, from, to } as const)
        : ({ type: 'transferSpeaker', fromTeam: src, from, toTeam: dst, to } as const)
    if (!(await run(action))) pending = null
  }

  interface Drag {
    team: number
    from: number
    /** The team the row would land in; another one only when it can take the speaker. */
    target: number
    to: number
    startX: number
    startY: number
    /** Page scroll at the start, so rows follow the pointer while the page scrolls. */
    scroll0: number
    x: number
    y: number
    dx: number
    dy: number
    step: number
    min: number
    max: number
  }
  let drag = $state<Drag | null>(null)
  // Plain records: hit testing reads them, nothing renders from them.
  const columns: Record<number, HTMLElement | null> = {}
  const lists: Record<number, HTMLElement | null> = {}

  /** Slots reachable from `from` without crossing a speech that already began. */
  function range(id: number, from: number): [number, number] {
    let min = from
    let max = from
    while (min > 0 && !locked(id, min - 1)) min--
    while (max < shown(id).length - 1 && !locked(id, max + 1)) max++
    return [min, max]
  }

  function onGripDown(e: PointerEvent, team: number, from: number) {
    if (e.button !== 0) return
    const grip = e.currentTarget as HTMLElement
    const row = grip.closest('li')
    const list = row?.parentElement
    if (!row || !list) return
    e.preventDefault()
    grip.setPointerCapture(e.pointerId)
    const [min, max] = range(team, from)
    const step = row.offsetHeight + parseFloat(getComputedStyle(list).rowGap || '0')
    const { clientX: x, clientY: y } = e
    drag = { team, from, target: team, to: from, startX: x, startY: y, scroll0: scrollY, x, y, dx: 0, dy: 0, step, min, max }
    cancelAnimationFrame(frame)
    frame = requestAnimationFrame(edgeScroll)
  }

  let frame = 0
  $effect(() => () => cancelAnimationFrame(frame))

  /** Scrolls the page while the pointer rests near the top or bottom edge, one frame at a time. */
  function edgeScroll() {
    const y = drag?.y ?? teamDrag?.y
    if (y === undefined) return
    const edge = 96
    const speed = y < edge ? y - edge : y > innerHeight - edge ? y - innerHeight + edge : 0
    if (speed !== 0) {
      const before = scrollY
      scrollBy(0, Math.round(speed / 5))
      if (scrollY !== before) {
        locate()
        locateTeam()
      }
    }
    frame = requestAnimationFrame(edgeScroll)
  }

  function onGripMove(e: PointerEvent) {
    if (!drag) return
    drag.x = e.clientX
    drag.y = e.clientY
    locate()
  }

  /** Finds where the lifted row would land under the pointer. */
  function locate() {
    if (!drag) return
    const scrolled = scrollY - drag.scroll0
    drag.dx = drag.x - drag.startX
    for (const id of order) {
      const box = columns[id]?.getBoundingClientRect()
      const list = lists[id]
      if (id === drag.team || !box || !list || !canTransfer(drag.team, id)) continue
      if (drag.x < box.left || drag.x > box.right || drag.y < box.top || drag.y > box.bottom) continue
      drag.target = id
      drag.dy = drag.y - drag.startY + scrolled
      const top = list.getBoundingClientRect().top
      drag.to = Math.min(shown(id).length, Math.max(0, Math.round((drag.y - top) / drag.step)))
      return
    }
    drag.target = drag.team
    const lo = (drag.min - drag.from) * drag.step
    const hi = (drag.max - drag.from) * drag.step
    drag.dy = Math.min(hi, Math.max(lo, drag.y - drag.startY + scrolled))
    drag.to = drag.from + Math.round(drag.dy / drag.step)
  }

  function onGripUp() {
    if (!drag) return
    const { team, from, target, to } = drag
    drag = null
    if (target !== team || to !== from) move(team, from, target, to)
  }

  function onGripKey(e: KeyboardEvent, team: number, i: number) {
    if (e.key === 'ArrowLeft' || e.key === 'ArrowRight') {
      const dst = order[order.indexOf(team) + (e.key === 'ArrowLeft' ? -1 : 1)]
      if (dst === undefined || !canTransfer(team, dst)) return
      e.preventDefault()
      move(team, i, dst, Math.min(i, shown(dst).length), true)
      return
    }
    const to = e.key === 'ArrowUp' ? i - 1 : e.key === 'ArrowDown' ? i + 1 : null
    if (to === null) return
    e.preventDefault()
    const [min, max] = range(team, i)
    if (to >= min && to <= max) move(team, i, team, to, true)
  }

  function shift(team: number, i: number): string | undefined {
    if (!drag) return undefined
    const { from, target, to, step, dx, dy } = drag
    if (team === drag.team && i === from) return `translate(${dx}px, ${dy}px)`
    if (target !== drag.team) {
      // Leaving: the rows below close the gap. Arriving: the rows from `to` make room.
      if (team === drag.team && i > from) return `translateY(${-step}px)`
      if (team === target && i >= to) return `translateY(${step}px)`
      return undefined
    }
    if (team !== drag.team) return undefined
    if (from < to && i > from && i <= to) return `translateY(${-step}px)`
    if (to < from && i >= to && i < from) return `translateY(${step}px)`
    return undefined
  }

  // Whole teams: a bench team dropped on a side takes it; a side team dropped on
  // the other side swaps them, or on a bench team hands its side to that team.
  interface TeamDrag {
    team: number
    startX: number
    startY: number
    scroll0: number
    x: number
    y: number
    dx: number
    dy: number
    over: number | null
  }
  let teamDrag = $state<TeamDrag | null>(null)

  function onTeamDown(e: PointerEvent, team: number) {
    if (e.button !== 0 || started) return
    e.preventDefault()
    ;(e.currentTarget as HTMLElement).setPointerCapture(e.pointerId)
    const { clientX: x, clientY: y } = e
    teamDrag = { team, startX: x, startY: y, scroll0: scrollY, x, y, dx: 0, dy: 0, over: null }
    cancelAnimationFrame(frame)
    frame = requestAnimationFrame(edgeScroll)
  }

  function onTeamMove(e: PointerEvent) {
    if (!teamDrag) return
    teamDrag.x = e.clientX
    teamDrag.y = e.clientY
    locateTeam()
  }

  function locateTeam() {
    if (!teamDrag) return
    const { x, y } = teamDrag
    teamDrag.dx = x - teamDrag.startX
    teamDrag.dy = y - teamDrag.startY + scrollY - teamDrag.scroll0
    const own = sideOf(teamDrag.team)
    teamDrag.over =
      order.find((id) => {
        if (id === teamDrag?.team || (own === null && sideOf(id) === null)) return false
        const box = columns[id]?.getBoundingClientRect()
        return !!box && x >= box.left && x <= box.right && y >= box.top && y <= box.bottom
      }) ?? null
  }

  function onTeamUp() {
    if (!teamDrag) return
    const { team, over } = teamDrag
    teamDrag = null
    if (over === null) return
    const target = sideOf(over)
    const side = target ?? sideOf(team)
    if (side !== null) run({ type: 'assignTeam', side, team: target === null ? over : team })
  }

  const teamShift = (id: number) =>
    teamDrag?.team === id ? `translate(${teamDrag.dx}px, ${teamDrag.dy}px)` : undefined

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

{#snippet notch(team: Team)}
  <button
    class="notch"
    disabled={started}
    aria-label={T.teamGrip(team.name)}
    title={T.teamGrip(team.name)}
    onpointerdown={(e) => onTeamDown(e, team.id)}
    onpointermove={onTeamMove}
    onpointerup={onTeamUp}
    onpointercancel={() => (teamDrag = null)}
  ></button>
{/snippet}

{#snippet lineup(id: number)}
  <ol class="speakers" class:dragging={drag !== null && (drag.team === id || drag.target === id)} bind:this={lists[id]}>
    {#each shown(id) as name, i (i)}
      <li class:lifted={drag?.team === id && drag.from === i} style:transform={shift(id, i)}>
        <span class="num">{i + 1}</span>
        <span class="name" class:empty={!name}>{name || T.speaker(i + 1)}</span>
        {#if locked(id, i)}
          <span class="locked" title={T.spoke}>
            <Icon name="lock" size={16} />
            <span class="visually-hidden">{T.spoke}</span>
          </span>
        {:else}
          <button
            class="grip"
            data-grip="{id}-{i}"
            aria-label={T.grip(name || T.speaker(i + 1), i + 1, shown(id).length)}
            onpointerdown={(e) => onGripDown(e, id, i)}
            onpointermove={onGripMove}
            onpointerup={onGripUp}
            onpointercancel={() => (drag = null)}
            onkeydown={(e) => onGripKey(e, id, i)}
          >
            <Icon name="grip" size={18} />
          </button>
        {/if}
      </li>
    {/each}
  </ol>
{/snippet}

<div class="teams-page">
  <section class="card board" aria-labelledby="board-title">
    <div class="title-row">
      <div>
        <h2 id="board-title" class="eyebrow">{T.teams(snap.teams.length)}</h2>
        <p class="hint">{T.reorderHint} {T.transferHint}{#if !started}{' '}{T.teamHint}{/if}</p>
      </div>
      <button class="btn small" disabled={snap.teams.length >= MAX_TEAMS} onclick={() => openEditor(null)}>
        <Icon name="plus" size={16} /> {T.newTeam}
      </button>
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

    <div class="sub-row">
      <h3 class="sub">{decided ? T.positions : T.inDebate}</h3>
      {#if decided}
        <button class="btn small" disabled={started} onclick={() => run({ type: 'swapSides' })}>
          <Icon name="swap" size={16} /> {T.swap}
        </button>
      {/if}
    </div>
    <div class="columns">
      {#each SIDES as side (side)}
        {@const team = teams[side]}
        {@const id = snap.sides[side]}
        <div
          class="column side-{decided ? side : 'none'}"
          class:team-lifted={teamDrag?.team === id}
          class:team-target={teamDrag?.over === id}
          style:transform={teamShift(id)}
          bind:this={columns[id]}
        >
          {@render notch(team)}
          <div class="column-head">
            <span class="position">{slotName(side)}</span>
            <div class="assign">
              <span class="monogram">{initials(team.name)}</span>
              <label class="grow">
                <span class="visually-hidden">{decided ? T.teamAt(POSITION[side]) : T.team(side + 1)}</span>
                <select class="input team-select" value={id} disabled={started} onchange={(e) => assign(e, side)}>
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
          {@render lineup(id)}
        </div>
      {/each}
    </div>

    {#if bench.length}
      <h3 class="sub">{T.bench}</h3>
      <div class="columns bench">
        {#each bench as t (t.id)}
          <div
            class="column side-none enter"
            class:team-lifted={teamDrag?.team === t.id}
            class:team-target={teamDrag?.over === t.id}
            style:transform={teamShift(t.id)}
            bind:this={columns[t.id]}
          >
            {@render notch(t)}
            <div class="assign">
              <span class="monogram">{initials(t.name)}</span>
              <strong class="grow team-name">{t.name}</strong>
              <button class="btn icon small ghost" onclick={() => openEditor(t)} title={T.edit}>
                <Icon name="edit" size={16} />
                <span class="visually-hidden">{T.editName(t.name)}</span>
              </button>
              <button class="btn icon small ghost" onclick={() => remove(t)} title={T.delete}>
                <Icon name="trash" size={16} />
                <span class="visually-hidden">{T.deleteName(t.name)}</span>
              </button>
            </div>
            {@render lineup(t.id)}
          </div>
        {/each}
      </div>
    {/if}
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

  .sub-row {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: var(--space-3);
  }
  .sub {
    font-size: 0.85rem;
    font-weight: 650;
    color: var(--text-muted);
  }
  .columns {
    display: grid;
    grid-template-columns: 1fr 1fr;
    gap: var(--space-4);
  }
  .columns.bench {
    grid-template-columns: repeat(auto-fill, minmax(240px, 1fr));
  }
  .column {
    position: relative;
  }
  /* Grabber bar: the whole strip above the card's content is the handle. */
  .notch {
    position: absolute;
    inset: 0 0 auto;
    height: var(--space-4);
    border: 0;
    border-radius: var(--radius-m) var(--radius-m) 0 0;
    background: transparent;
    cursor: grab;
    touch-action: none;
  }
  .notch::after {
    content: '';
    position: absolute;
    top: 6px;
    left: 50%;
    width: 40px;
    height: 4px;
    margin-left: -20px;
    border-radius: var(--radius-pill);
    background: color-mix(in oklab, var(--text-muted) 55%, transparent);
    transition: background-color var(--duration-standard) var(--ease-out);
  }
  .notch:hover::after,
  .notch:focus-visible::after,
  .team-lifted .notch::after {
    background: var(--text);
  }
  .notch:disabled {
    cursor: default;
  }
  .notch:disabled::after {
    display: none;
  }
  .team-lifted {
    position: relative;
    background-color: var(--surface);
    z-index: var(--z-raised);
    box-shadow: var(--shadow-floating);
  }
  .team-lifted .notch {
    cursor: grabbing;
  }
  .team-target {
    outline: 2px dashed var(--side);
    outline-offset: 2px;
  }
  .team-name {
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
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
  dialog[open]::backdrop {
    animation: fade var(--duration-standard) ease;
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
    .columns,
    .columns.bench {
      grid-template-columns: 1fr;
    }
  }
  @media (prefers-reduced-motion: reduce) {
    .speakers.dragging li:not(.lifted) {
      transition: none;
    }
    dialog[open],
    dialog[open]::backdrop {
      animation: none;
    }
  }
</style>
