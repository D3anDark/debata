import { bellMarks } from './timing'
import { ring } from './bell'
import type { Settings, Turn } from './types'

/** Larger jumps come from reconnects or manual corrections, not from time passing. */
const MAX_STEP_MS = 2500

/** Rings when the running clock crosses a protected-time or end-of-time mark. */
export function useBells(
  read: () => { turn: Turn | undefined; settings: Settings | undefined; elapsed: number; running: boolean },
  enabled: () => boolean,
) {
  let lastId = -1
  let last = 0
  $effect(() => {
    const { turn, settings, elapsed, running } = read()
    if (!turn || !settings) return
    const fresh = turn.id !== lastId || !running
    const prev = last
    lastId = turn.id
    last = elapsed
    if (fresh || elapsed <= prev || elapsed - prev > MAX_STEP_MS || !enabled()) return
    let strikes = 0
    for (const [mark, n] of bellMarks(turn, settings)) {
      if (prev < mark && elapsed >= mark) strikes = Math.max(strikes, n)
    }
    if (strikes) ring(strikes)
  })
}
