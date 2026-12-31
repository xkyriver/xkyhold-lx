// What's new, newest first: only what people notice, in short sentences and
// both languages. A version that only fixes things has no entry here, so it
// says nothing after the update; it is in CHANGELOG.md. The same as in
// XkyHold; scripts/check-news.mjs checks it.

import type { Lang } from './i18n.svelte'

export interface News {
  version: string
  /** DD/MM/YYYY */
  date: string
  items: Record<Lang, string>[]
}

export const NEWS: News[] = [
  {
    version: '1.0.17',
    date: '26/12/2026',
    items: [
      {
        en: 'The top of the window shows the first letter of your Google account. The address is one click away.',
        'pt-PT': 'O topo da janela mostra a primeira letra da tua conta Google. O endereço está a um clique.',
      },
    ],
  },
  {
    version: '1.0.15',
    date: '26/12/2026',
    items: [
      {
        en: 'Report a problem by email. You see everything it has before you send it.',
        'pt-PT': 'Reportar um problema por email. Vês tudo o que leva antes de o enviares.',
      },
    ],
  },
  {
    version: '1.0.14',
    date: '26/12/2026',
    items: [
      {
        en: '“Change account…” moves to another Google account.',
        'pt-PT': '“Mudar de conta…” passa para outra conta Google.',
      },
    ],
  },
  {
    version: '1.0.13',
    date: '26/12/2026',
    items: [
      {
        en: 'The app opens faster, and Restore shows your backups much sooner.',
        'pt-PT': 'A app abre mais depressa e o Restaurar mostra as cópias muito mais cedo.',
      },
      {
        en: 'When something takes a while to load, words that change show that the app is working.',
        'pt-PT': 'Quando algo demora a carregar, palavras que vão mudando mostram que a app está a trabalhar.',
      },
    ],
  },
  {
    version: '1.0.12',
    date: '26/12/2026',
    items: [
      {
        en: 'Home says first how your files are, and what needs you.',
        'pt-PT': 'O Início diz primeiro como estão os teus ficheiros e o que precisa de ti.',
      },
      {
        en: 'Restore lists the backups by month.',
        'pt-PT': 'O Restaurar mostra as cópias por mês.',
      },
    ],
  },
  {
    version: '1.0.11',
    date: '26/12/2026',
    items: [
      {
        en: 'Settings is one short list, with what each thing is set to.',
        'pt-PT': 'As Definições são uma lista curta, com o valor de cada coisa à vista.',
      },
    ],
  },
  {
    version: '1.0.5',
    date: '23/12/2026',
    items: [
      {
        en: 'Once a month, XkyHold-lx checks that every part of the backup is there.',
        'pt-PT': 'Uma vez por mês, o XkyHold-lx verifica que a cópia está completa.',
      },
      {
        en: 'It asks now and then whether you still know your password.',
        'pt-PT': 'De vez em quando, pergunta se ainda sabes a tua palavra-passe.',
      },
    ],
  },
  {
    version: '1.0.3',
    date: '26/11/2026',
    items: [
      {
        en: 'Turn off the computer when the backup finishes.',
        'pt-PT': 'Desligar o computador quando a cópia terminar.',
      },
    ],
  },
  {
    version: '1.0.2',
    date: '15/11/2026',
    items: [
      {
        en: 'XkyHold-lx tells you when a new version is out.',
        'pt-PT': 'O XkyHold-lx avisa-te quando sai uma versão nova.',
      },
    ],
  },
]

/** The last version whose news this computer showed. */
const SEEN_KEY = 'xkyhold-lx.newsSeen'

/** Is `a` a higher version than `b`? Both are x.y.z. */
export function higher(a: string, b: string): boolean {
  const [x, y] = [a, b].map((v) => v.split('.').map(Number))
  for (let i = 0; i < 3; i++) if (x[i] !== y[i]) return x[i] > y[i]
  return false
}

type Store = Pick<Storage, 'getItem' | 'setItem'>

/**
 * What came out since the last version used on this computer; nothing for
 * someone new. `configured`: a backup was set up here before this window opened.
 */
export function unseenNews(running: string, configured: boolean, news = NEWS, kept?: Store): News[] {
  try {
    const store = kept ?? localStorage
    const seen = store.getItem(SEEN_KEY)
    if (seen && /^\d+\.\d+\.\d+$/.test(seen)) return news.filter((n) => higher(n.version, seen))
    // Used before, with no version kept: only this one, never the whole list.
    const current = configured ? news.filter((n) => n.version === running) : []
    if (current.length === 0) store.setItem(SEEN_KEY, running)
    return current
  } catch {
    // no storage: it would show every time
    return []
  }
}

export function markNewsSeen(running: string, kept?: Store): void {
  try {
    (kept ?? localStorage).setItem(SEEN_KEY, running)
  } catch {
    // the notice shows again
  }
}
