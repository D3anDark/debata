import { localized } from './i18n.svelte'
export type ThemeChoice = 'auto' | 'light' | 'dark'
const STORAGE = 'debata.theme'

export function loadTheme(): ThemeChoice {
  const t = localStorage.getItem(STORAGE)
  return t === 'light' || t === 'dark' ? t : 'auto'
}

export function applyTheme(t: ThemeChoice) {
  if (t === 'auto') {
    delete document.documentElement.dataset.theme
    localStorage.removeItem(STORAGE)
  } else {
    document.documentElement.dataset.theme = t
    localStorage.setItem(STORAGE, t)
  }
}

export const NEXT_THEME: Record<ThemeChoice, ThemeChoice> = { auto: 'dark', dark: 'light', light: 'auto' }
export const THEME_LABEL = localized<Record<ThemeChoice, string>>({
  pl: { auto: 'Motyw: systemowy', dark: 'Motyw: ciemny', light: 'Motyw: jasny' },
  en: { auto: 'Theme: system', dark: 'Theme: dark', light: 'Theme: light' },
})
