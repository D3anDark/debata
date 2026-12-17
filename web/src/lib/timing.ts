import { localized } from './i18n.svelte'
import type { Settings, Side, Snapshot, Team, Turn } from './types'

export type Phase = 'ready' | 'protected' | 'open' | 'closing' | 'plain' | 'over' | 'cut'

export const PHASE_LABEL = localized<Record<Phase, string>>({
  pl: {
    ready: 'Gotowe do rozpoczęcia',
    protected: 'Czas chroniony',
    open: 'Można zgłaszać informacje',
    closing: 'Czas chroniony, ostatnie sekundy',
    plain: 'Trwa wystąpienie',
    over: 'Czas minął, prosimy kończyć',
    cut: 'Koniec czasu',
  },
  en: {
    ready: 'Ready to start',
    protected: 'Protected time',
    open: 'Points of information allowed',
    closing: 'Protected time, final seconds',
    plain: 'Speech in progress',
    over: 'Time is up, please finish',
    cut: 'Time over',
  },
})

export const KIND_LABEL = localized<Record<Turn['kind'], string>>({
  pl: { speech: 'Mowa', adVocem: 'Ad vocem', reply: 'Odpowiedź na ad vocem', floor: 'Głos z sali' },
  en: { speech: 'Speech', adVocem: 'Ad vocem', reply: 'Reply to ad vocem', floor: 'Floor speech' },
})

const T = localized({
  pl: { speaker: (n: number) => `Mówca ${n}`, nth: (n: number) => `${n}. mówca`, floor: 'Sala' },
  en: { speaker: (n: number) => `Speaker ${n}`, nth: (n: number) => `Speaker ${n}`, floor: 'Floor' },
})

export function protectedMs(turn: Turn, s: Settings): number {
  return turn.kind === 'speech' ? s.protectedSecs * 1000 : 0
}

export function phaseOf(turn: Turn, s: Settings, elapsed: number, running: boolean): Phase {
  const d = turn.durationSecs * 1000
  if (elapsed >= d + s.graceSecs * 1000) return 'cut'
  if (elapsed >= d) return 'over'
  if (elapsed === 0 && !running) return 'ready'
  if (turn.kind !== 'speech') return 'plain'
  const p = protectedMs(turn, s)
  if (elapsed < p) return 'protected'
  if (elapsed >= d - p) return 'closing'
  return 'open'
}

/** Bell thresholds in ms with the number of strikes for each. */
export function bellMarks(turn: Turn, s: Settings): [number, number][] {
  const d = turn.durationSecs * 1000
  const marks: [number, number][] = [
    [d, 2],
    [d + s.graceSecs * 1000, 3],
  ]
  const p = protectedMs(turn, s)
  if (p > 0) marks.unshift([p, 1], [d - p, 1])
  return marks
}

/** Remaining time rounded up so a fresh 4 minute speech reads 4:00, overtime counts up. */
export function formatRemaining(turn: Turn, elapsed: number): string {
  const left = turn.durationSecs * 1000 - elapsed
  if (left > 0) return formatSecs(Math.ceil(left / 1000))
  const over = Math.floor(-left / 1000)
  return over === 0 ? '0:00' : `+${formatSecs(over)}`
}

export function formatSecs(total: number): string {
  const sign = total < 0 ? '−' : ''
  const t = Math.abs(total)
  const ss = String(t % 60).padStart(2, '0')
  if (t < 3600) return `${sign}${Math.floor(t / 60)}:${ss}`
  return `${sign}${Math.floor(t / 3600)}:${String(Math.floor(t / 60) % 60).padStart(2, '0')}:${ss}`
}

export const POSITION = localized({ pl: ['Propozycja', 'Opozycja'], en: ['Proposition', 'Opposition'] })

const MISSING: Team = { id: 0, name: '?', speakers: [] }

export function sideTeam(snap: Snapshot, side: Side): Team {
  return snap.teams.find((t) => t.id === snap.sides[side]) ?? MISSING
}

export function sideTeams(snap: Snapshot): [Team, Team] {
  return [sideTeam(snap, 0), sideTeam(snap, 1)]
}

export function speakerName(snap: Snapshot, turn: Turn): string {
  if (turn.kind === 'speech' && turn.side !== null && turn.slot !== null) {
    return sideTeam(snap, turn.side).speakers[turn.slot] || T.speaker(turn.slot + 1)
  }
  return turn.speaker || KIND_LABEL[turn.kind]
}

export function turnRole(snap: Snapshot, turn: Turn): string {
  const side =
    turn.side === null
      ? T.floor
      : sidesDecided(snap)
        ? `${sideTeam(snap, turn.side).name} (${POSITION[turn.side]})`
        : sideTeam(snap, turn.side).name
  if (turn.kind === 'speech' && turn.slot !== null) return `${T.nth(turn.slot + 1)} · ${side}`
  return `${KIND_LABEL[turn.kind]} · ${side}`
}

/** Up to two initials for a team monogram. */
export function initials(name: string): string {
  const words = name.trim().split(/\s+/).filter(Boolean)
  const letters = words.length > 1 ? words[0][0] + words[1][0] : (words[0] ?? '?').slice(0, 2)
  return letters.toUpperCase()
}

/** Mirrors the server: a slot whose speech began cannot move. */
export function slotLocked(snap: Snapshot, side: Side, slot: number): boolean {
  return snap.turns.some(
    (t, i) =>
      t.kind === 'speech' &&
      t.side === side &&
      t.slot === slot &&
      (i < snap.current || t.elapsedMs > 0 || (i === snap.current && snap.live.running)),
  )
}

/** Formats a stored access code for reading aloud: ABCDE-FGHJK. */
export function formatCode(code: string): string {
  return code.length === 10 ? `${code.slice(0, 5)}-${code.slice(5)}` : code
}

export interface VoteShift {
  yes: number
  no: number
  /** Side whose support grew more, null on a tie. */
  leader: 0 | 1 | null
}

export function voteShift(snap: Snapshot): VoteShift | null {
  const { before, after } = snap.votes
  if (!before || !after) return null
  const yes = after.yes - before.yes
  const no = after.no - before.no
  return { yes, no, leader: yes > no ? 0 : no > yes ? 1 : null }
}

export function signed(n: number): string {
  return n > 0 ? `+${n}` : n < 0 ? `−${-n}` : '0'
}

/** Parses "m:ss" or whole minutes ("4") into seconds. */
export function parseClock(text: string): number | null {
  const m = text.trim().match(/^(\d{1,2})(?::([0-5]\d))?$/)
  if (!m) return null
  return Number(m[1]) * 60 + Number(m[2] ?? 0)
}

export function debateStarted(snap: Snapshot): boolean {
  return snap.live.running || snap.current > 0 || snap.turns.some((t) => t.elapsedMs > 0)
}

/** Whether screens may call the teams Propozycja and Opozycja yet. */
export function sidesDecided(snap: Snapshot): boolean {
  return snap.sidesDecided || debateStarted(snap)
}
