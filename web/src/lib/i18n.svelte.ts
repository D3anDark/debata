export type Lang = 'pl' | 'en'
export const LANGS: Lang[] = ['pl', 'en']
export const LANG_NAME: Record<Lang, string> = { pl: 'Polski', en: 'English' }
const STORAGE = 'debata.lang'

function initial(): Lang {
  const saved = localStorage.getItem(STORAGE)
  if (saved === 'pl' || saved === 'en') return saved
  return navigator.language.toLowerCase().startsWith('pl') ? 'pl' : 'en'
}

export const locale = $state<{ lang: Lang }>({ lang: initial() })
document.documentElement.lang = locale.lang

/** `persist` is false on the public screen, which follows the debate's language instead of the device's. */
export function setLang(lang: Lang, persist = true) {
  locale.lang = lang
  document.documentElement.lang = lang
  if (persist) localStorage.setItem(STORAGE, lang)
}

/**
 * Strings of one component in both languages. Every property read goes to the current
 * language, so templates update when it changes. `en` must have the same keys as `pl`.
 */
export function localized<T extends object>(dict: { pl: T; en: NoInfer<T> }): T {
  return new Proxy(dict.pl, { get: (_, key) => Reflect.get(dict[locale.lang], key) })
}

/** Polish plural form: 1 osoba, 2-4 osoby, 5 osób (12-14 osób). */
export function plural(n: number, one: string, few: string, many: string): string {
  if (n === 1) return one
  const d = n % 10
  const t = n % 100
  return d >= 2 && d <= 4 && (t < 12 || t > 14) ? few : many
}
