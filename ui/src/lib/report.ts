// How long the address of a report is, to know if it can be opened. The
// address itself is made in crates/app/src/report.rs; scripts/check-report.mjs
// checks that both agree.

export const SUPPORT = 'support@xkyhold.xkyriver.com'

/** Gmail refuses addresses much longer than this. */
export const MAX_ADDRESS = 6000

/** As `encode` there: these five are encoded too. */
const encode = (text: string) => encodeURIComponent(text).replace(/[!'()*]/g, (c) => `%${c.charCodeAt(0).toString(16).toUpperCase()}`)

/** In the Google account given; with none, Google asks which one to use. */
export function gmailLength(account: string | null, subject: string, body: string): number {
  const message = `view=cm&fs=1&to=${encode(SUPPORT)}&su=${encode(subject)}&body=${encode(body)}`
  return account
    ? `https://mail.google.com/mail/?authuser=${encode(account)}&${message}`.length
    : `https://accounts.google.com/AccountChooser?service=mail&continue=${encode(`https://mail.google.com/mail/?${message}`)}`.length
}

export const mailtoLength = (subject: string, body: string): number =>
  `mailto:${SUPPORT}?subject=${encode(subject)}&body=${encode(body.replace(/\r?\n/g, '\r\n'))}`.length
