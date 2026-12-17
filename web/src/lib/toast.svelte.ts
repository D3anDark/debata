import { localized } from './i18n.svelte'
import { send } from './sync.svelte'
import type { Action, Screen } from './types'

const MAX_TOASTS = 3
const TOAST_MS = 4500

interface Toast {
  id: number
  text: string
}

let nextId = 1
export const toasts = $state<Toast[]>([])

export function toast(text: string) {
  const id = nextId++
  toasts.push({ id, text })
  if (toasts.length > MAX_TOASTS) toasts.shift()
  setTimeout(() => {
    const i = toasts.findIndex((t) => t.id === id)
    if (i >= 0) toasts.splice(i, 1)
  }, TOAST_MS)
}

/** Sends an action and surfaces a refusal; resolves true on success. */
export async function run(action: Action): Promise<boolean> {
  const err = await send(action)
  if (err) toast(err)
  return err === null
}

export const SCREEN_LABEL = localized<Record<Screen, string>>({
  pl: { lobby: 'Teza i składy', toss: 'Losowanie', speech: 'Wystąpienia', results: 'Wyniki' },
  en: { lobby: 'Motion and teams', toss: 'Coin toss', speech: 'Speeches', results: 'Results' },
})

const T = localized({
  pl: { confirm: (now: string, next: string) => `Publiczność widzi teraz: ${now}.\nPokazać: ${next}?` },
  en: { confirm: (now: string, next: string) => `The audience now sees: ${now}.\nShow: ${next}?` },
})

/** Switches the public screen only after the operator confirms, since the audience sees it at once. */
export function showScreen(current: Screen, next: Screen) {
  if (current === next) return
  if (!confirm(T.confirm(SCREEN_LABEL[current], SCREEN_LABEL[next]))) return
  run({ type: 'setScreen', screen: next })
}
