import type { Lang } from './i18n.svelte'
export type Side = 0 | 1
export type TurnKind = 'speech' | 'adVocem' | 'reply' | 'floor'
export type Screen = 'lobby' | 'speech' | 'results' | 'toss'
export type Role = 'admin' | 'marshal' | 'judge'
export type Verdict = 'proposition' | 'opposition' | 'draw'
export type VotePhase = 'before' | 'after'

export interface Team {
  id: number
  name: string
  speakers: string[]
}

export interface Settings {
  speechSecs: number
  protectedSecs: number
  poiSecs: number
  adVocemSecs: number
  replySecs: number
  floorSecs: number
  graceSecs: number
  adVocemLimit: number
  /** Language of the public screen and of new team names. */
  language: Lang
}

export interface Turn {
  id: number
  kind: TurnKind
  side: Side | null
  slot: number | null
  speaker: string
  durationSecs: number
  elapsedMs: number
  pois: number
}

export interface Tally {
  yes: number
  no: number
  abstain: number
}

export type JuryMode = 'vote' | 'simple' | 'advanced'

/** Score fields are `null` until filled. */
export interface Card {
  /** Per side, per speaking slot: content presentation, role fulfilment (0-5). */
  speakers: [(number | null)[][], (number | null)[][]]
  /** Per side: interpretation, coherence, argumentation, rebuttal, questions (0-10). */
  team: [(number | null)[], (number | null)[]]
  winner: Side | null
}

export interface Judge {
  id: number
  name: string
  card: Card
}

export interface JuryResult {
  mode: JuryMode
  judges: { id: number; name: string; winner: Side | null; totals: [number, number] | null }[]
  votes: [number, number]
  /** Average totals over complete cards, advanced mode only. */
  points: [number, number] | null
}

export interface Snapshot {
  motion: string
  /** Every known team; `sides` says which two debate. */
  teams: Team[]
  /** Team ids on the proposition and opposition side. */
  sides: [number, number]
  settings: Settings
  turns: Turn[]
  current: number
  poi: { by: string; startedAt: number } | null
  screen: Screen
  votes: { before: Tally | null; after: Tally | null }
  verdict: Verdict | null
  toss: { id: number; at: number; names: [string, string] } | null
  /** False until a coin toss or the operator settles which team takes which side. */
  sidesDecided: boolean
  prepStartAt: string | null
  /** Judges' cards, sent to the panel only. */
  jury?: { mode: JuryMode; judges: Judge[] }
  /** Panel always; public screen only on the results screen. */
  juryResult: JuryResult | null
  live: { elapsedMs: number; running: boolean; poiElapsedMs: number | null; tossAgeMs: number | null; prepLeftMs: number | null }
}

export type Action =
  | { type: 'configure'; motion: string; settings: Settings }
  | { type: 'saveTeam'; id: number | null; name: string; speakers: string[] }
  | { type: 'deleteTeam'; id: number }
  | { type: 'assignTeam'; side: Side; team: number }
  | { type: 'swapSides' }
  | { type: 'decideSides' }
  | { type: 'startPrep'; secs: number; startAt?: string }
  | { type: 'stopPrep' }
  | { type: 'coinToss'; teams: [number, number] }
  | { type: 'drawSquads'; count: number; perTeam: number; names: string[] }
  | { type: 'moveSpeaker'; side: Side; from: number; to: number }
  | { type: 'transferSpeaker'; fromTeam: number; from: number; toTeam: number; to: number }
  | { type: 'start' }
  | { type: 'pause' }
  | { type: 'addTime'; secs: number }
  | { type: 'resetTimer' }
  | { type: 'goto'; index: number }
  | { type: 'insert'; kind: Exclude<TurnKind, 'speech'>; side: Side | null; speaker: string }
  | { type: 'removeTurn'; id: number }
  | { type: 'setDuration'; id: number; secs: number }
  | { type: 'poiStart'; by: string }
  | { type: 'poiEnd' }
  | { type: 'setScreen'; screen: Screen }
  | { type: 'setVotes'; phase: VotePhase; tally: Tally | null }
  | { type: 'setVerdict'; verdict: Verdict | null }
  | { type: 'resetDebate' }
  | { type: 'setJuryMode'; mode: JuryMode }
  | { type: 'saveJudge'; id: number | null; name: string }
  | { type: 'deleteJudge'; id: number }
  | { type: 'scoreSpeaker'; judge: number; side: Side; slot: number; category: number; value: number | null }
  | { type: 'scoreTeam'; judge: number; side: Side; category: number; value: number | null }
  | { type: 'setJudgeWinner'; judge: number; side: Side | null }

export interface AccessCode {
  code: string
  label: string
  createdAt: number
  /** Set on a judge's personal code. */
  judge?: number
}
