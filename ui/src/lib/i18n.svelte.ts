// English is the source language: the key is the English text. Other
// languages map each key to its translation; a missing entry falls back to
// English, so the window never shows a blank label. Same scheme as XkyHold.

import { ptPT } from './i18n.pt-PT'

export type Lang = 'en' | 'pt-PT'
export const LANGUAGES: { id: Lang; name: string }[] = [
  { id: 'en', name: 'English' },
  { id: 'pt-PT', name: 'Português' },
]

const dictionaries: Record<Lang, Record<string, string>> = { en: {}, 'pt-PT': ptPT }

/** The system language, used until one is chosen in Settings. */
export function systemLang(): Lang {
  return typeof navigator !== 'undefined' && navigator.language?.toLowerCase().startsWith('pt') ? 'pt-PT' : 'en'
}

export const i18n = $state({ lang: systemLang() })

export function applyLanguage(lang: string | null | undefined): void {
  i18n.lang = lang === 'en' || lang === 'pt-PT' ? lang : systemLang()
  document.documentElement.lang = i18n.lang
}

export function translate(lang: Lang, key: string, vars: Record<string, string | number> = {}): string {
  const text = dictionaries[lang][key] ?? key
  return text.replace(/\{(\w+)\}/g, (whole, name: string) => (name in vars ? String(vars[name]) : whole))
}

/** Translates `key` into the current language. Reactive in templates. */
export const t = (key: string, vars?: Record<string, string | number>): string => translate(i18n.lang, key, vars)

/** "1 file" or "3 files", in the current language. */
export const fileCount = (n: number): string => (n === 1 ? t('1 file') : t('{files} files', { files: n.toLocaleString(i18n.lang) }))

/** "Today, 09:12", "Yesterday, 18:40" or "03/10/2026, 08:05", the same in both languages. */
export function formatWhen(iso: string, now: Date = new Date(), lang: Lang = i18n.lang): string {
  const date = new Date(iso)
  const two = (n: number) => String(n).padStart(2, '0')
  const time = `${two(date.getHours())}:${two(date.getMinutes())}`
  const dayStart = (d: Date) => new Date(d.getFullYear(), d.getMonth(), d.getDate()).getTime()
  const days = Math.round((dayStart(now) - dayStart(date)) / 86_400_000)
  if (days === 0) return translate(lang, 'Today, {time}', { time })
  if (days === 1) return translate(lang, 'Yesterday, {time}', { time })
  return `${two(date.getDate())}/${two(date.getMonth() + 1)}/${date.getFullYear()}, ${time}`
}
