import { locale } from './i18n.svelte'
/**
 * Copies `text`. `navigator.clipboard` exists only in secure contexts, and the
 * panel is usually opened over plain http on a LAN address, so fall back to
 * `execCommand('copy')` and, if that fails too, a prompt to copy by hand.
 * Returns false only when the text went to the prompt.
 */
export async function copyText(text: string): Promise<boolean> {
  try {
    await navigator.clipboard.writeText(text)
    return true
  } catch {
    const area = document.createElement('textarea')
    area.value = text
    area.setAttribute('readonly', '')
    area.style.position = 'fixed'
    area.style.opacity = '0'
    document.body.append(area)
    area.select()
    const ok = document.execCommand('copy')
    area.remove()
    if (!ok) prompt(locale.lang === 'en' ? 'Copy manually:' : 'Skopiuj ręcznie:', text)
    return ok
  }
}
