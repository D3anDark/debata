import { locale, localized } from './i18n.svelte'
import type { AccessCode, Action, Role, Snapshot } from './types'

const ROOMS_STORAGE = 'debata.rooms'
const MAX_SAVED_ROOMS = 30
const WATCHDOG_MS = 40_000

/** Live view of the debate. One instance per page, closed on teardown. */
export class Sync {
  snap = $state.raw<Snapshot | null>(null)
  receivedAt = $state(0)
  connected = $state(false)
  /** The debate was deleted or never existed; no more reconnects. */
  missing = $state(false)

  #ws: WebSocket | null = null
  #retry = 0
  #timer: ReturnType<typeof setTimeout> | undefined
  #watchdog: ReturnType<typeof setTimeout> | undefined
  #closed = false
  #room: string
  #key: string

  /** With a panel or judge key the server also sends jury cards. */
  constructor(room: string, key = '') {
    this.#room = room
    this.#key = key
    this.#open()
  }

  get room() {
    return this.#room
  }

  #open() {
    const proto = location.protocol === 'https:' ? 'wss:' : 'ws:'
    const ws = new WebSocket(`${proto}//${location.host}/api/d/${this.#room}/ws`)
    this.#ws = ws
    ws.onopen = () => {
      this.#retry = 0
      this.connected = true
      if (this.#key) ws.send(JSON.stringify({ key: this.#key }))
    }
    ws.onmessage = (e) => {
      this.snap = JSON.parse(e.data)
      this.receivedAt = performance.now()
      this.#arm()
    }
    ws.onclose = () => {
      this.connected = false
      clearTimeout(this.#watchdog)
      if (this.#closed) return
      const delay = Math.min(500 * 2 ** this.#retry++, 5000)
      this.#timer = setTimeout(async () => {
        if (await roomExists(this.#room) === false) {
          this.missing = true
          return
        }
        if (!this.#closed) this.#open()
      }, delay)
    }
    this.#arm()
  }

  /** The server sends at least every 15 s, silence means a dead link. */
  #arm() {
    clearTimeout(this.#watchdog)
    this.#watchdog = setTimeout(() => this.#ws?.close(), WATCHDOG_MS)
  }

  elapsedAt(now: number): number {
    const live = this.snap?.live
    if (!live) return 0
    return live.running ? live.elapsedMs + Math.max(0, now - this.receivedAt) : live.elapsedMs
  }

  poiElapsedAt(now: number): number | null {
    const ms = this.snap?.live.poiElapsedMs
    return ms == null ? null : ms + Math.max(0, now - this.receivedAt)
  }

  prepLeftAt(now: number): number | null {
    const ms = this.snap?.live.prepLeftMs
    return ms == null ? null : Math.max(0, ms - Math.max(0, now - this.receivedAt))
  }

  close() {
    this.#closed = true
    clearTimeout(this.#timer)
    clearTimeout(this.#watchdog)
    this.#ws?.close()
  }
}

export interface SavedRoom {
  room: string
  key: string
  role: Role
  judge?: number
  motion: string
  savedAt: number
}

export function savedRooms(): SavedRoom[] {
  try {
    const list: unknown = JSON.parse(localStorage.getItem(ROOMS_STORAGE) ?? '[]')
    if (!Array.isArray(list)) return []
    return list.filter((r) => typeof r?.room === 'string' && typeof r?.key === 'string')
  } catch {
    return []
  }
}

function writeRooms(list: SavedRoom[]) {
  localStorage.setItem(ROOMS_STORAGE, JSON.stringify(list.slice(0, MAX_SAVED_ROOMS)))
}

export function saveRoom(entry: Omit<SavedRoom, 'savedAt' | 'motion'> & { motion?: string }) {
  const list = savedRooms()
  const old = list.find((r) => r.room === entry.room)
  writeRooms([
    { motion: old?.motion ?? '', ...entry, savedAt: Date.now() },
    ...list.filter((r) => r.room !== entry.room),
  ])
}

export function forgetRoom(room: string) {
  writeRooms(savedRooms().filter((r) => r.room !== room))
}

/** Keeps the motion next to the saved key so the home page can name the debate. */
export function rememberMotion(room: string, motion: string) {
  const list = savedRooms()
  const entry = list.find((r) => r.room === room)
  if (!entry || entry.motion === motion) return
  entry.motion = motion
  writeRooms(list)
}

export interface Session {
  room: string
  key: string
  /** Set when the server stops accepting the key, e.g. after the admin revoked it. */
  lost: boolean
}

/** The debate this page works on; one per tab. */
export const session = $state<Session>({ room: '', key: '', lost: false })

export interface WhoAmI {
  room: string
  role: Role
  judge?: number
}

const T = localized({
  pl: { status: (n: number) => `Błąd serwera (${n})`, offline: 'Brak połączenia z serwerem', invalid: 'Nieprawidłowa odpowiedź serwera' },
  en: { status: (n: number) => `Server error (${n})`, offline: 'No connection to the server', invalid: 'Invalid server response' },
})

type Failure = { ok: false; error: string; status?: number }
type Result<T> = { ok: true; value: T } | Failure

async function call(method: string, path: string, key: string, body?: unknown): Promise<{ ok: true; res: Response } | Failure> {
  try {
    const res = await fetch(path, {
      method,
      headers: { 'content-type': 'application/json', 'x-debata-key': key },
      body: body === undefined ? undefined : JSON.stringify(body),
      signal: AbortSignal.timeout(5000),
    })
    if (res.ok) return { ok: true, res }
    const err: { error?: string; errorEn?: string } | null = await res.json().catch(() => null)
    const text = locale.lang === 'en' ? (err?.errorEn ?? err?.error) : err?.error
    return { ok: false, error: text ?? T.status(res.status), status: res.status }
  } catch {
    return { ok: false, error: T.offline }
  }
}

async function json<T>(r: { ok: true; res: Response } | Failure): Promise<Result<T>> {
  if (!r.ok) return r
  try {
    return { ok: true, value: await r.res.json() }
  } catch {
    return { ok: false, error: T.invalid }
  }
}

/** Calls the current debate with the session key. */
async function request(method: string, path: string, body?: unknown) {
  const r = await call(method, `/api/d/${session.room}${path}`, session.key, body)
  if (!r.ok && r.status === 401) session.lost = true
  return r
}

/** null when the server could not be asked. */
export async function roomExists(room: string): Promise<boolean | null> {
  const r = await call('GET', `/api/d/${room}`, '')
  if (r.ok) return true
  return r.status === 404 ? false : null
}

export const createDebate = async () =>
  json<{ id: string; key: string }>(await call('POST', '/api/debates', '', { language: locale.lang }))

export const join = async (code: string) => json<WhoAmI>(await call('POST', '/api/join', '', { code }))

/** Who the key is in the given debate; status 401 for a wrong code, 404 for a missing debate. */
export const whoAmI = async (room: string, key: string) => json<WhoAmI>(await call('GET', `/api/d/${room}/key`, key))

/** Sends an action, resolves to an error message or null. */
export async function send(action: Action): Promise<string | null> {
  const r = await request('POST', '/action', action)
  return r.ok ? null : r.error
}

export async function deleteDebate(): Promise<string | null> {
  const r = await request('DELETE', '')
  return r.ok ? null : r.error
}

export const codesApi = {
  list: async () => json<AccessCode[]>(await request('GET', '/codes')),
  create: async (label: string, judge?: number) => json<AccessCode>(await request('POST', '/codes', { label, judge })),
  revoke: async (code: string) => {
    const r = await request('DELETE', `/codes/${encodeURIComponent(code)}`)
    return r.ok ? null : r.error
  },
}

/** Panel or judge link for a code; the key stays in the fragment, out of server logs. */
export const inviteLink = (room: string, code: string) => `${location.origin}/#/d/${room}/panel?klucz=${code}`
