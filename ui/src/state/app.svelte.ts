// The window's state: what the engine reported last, the job running, and
// the banners. Screens read `app` and call the functions below.

import { api, on } from '../lib/api'
import type { Available, JobDone, LastCheck, Secret, Settings, Status, UiError } from '../lib/api'
import { formatBytes } from '../lib/format'
import { applyLanguage, fileCount, formatWhen, i18n, t } from '../lib/i18n.svelte'

export type View = 'home' | 'restore' | 'settings'
/** The pages inside Settings. */
export type Page = 'what' | 'check' | 'place' | 'password' | 'about'

/** The shortest password a backup accepts. */
export const MIN_PASSWORD = 8

export interface Job {
  kind: 'backup' | 'restore' | 'check'
  files: number
  bytes: number
  current: string
  /** What a backup does before or after copying files. */
  phase: 'repair' | 'check' | 'cleanup' | null
}

export const app = $state({
  ready: false,
  status: null as Status | null,
  view: 'home' as View,
  /** The page open in Settings; null for its list. */
  page: null as Page | null,
  /** The time of the backup Restore opens by itself; null for its list. */
  restoreFrom: null as string | null,
  /** The configured backup could not be opened with the keyring: ask for the password. */
  needsPassword: false,
  opening: false,
  job: null as Job | null,
  error: null as string | null,
  /** "Report a problem" is open. */
  reporting: false,
  /** What's new is open: what was not seen yet (from the notice), or all of it. */
  newsOpen: null as 'unseen' | 'all' | null,
  /** The last error was the Google session running out. */
  expired: false,
  notice: null as string | null,
  /** A folder to offer to open, with the notice. */
  noticeFolder: null as string | null,
  reminderDismissed: false,
  /** The window was asked to close while a job runs. */
  closing: false,
  /** The Google sign-in address, in case the browser did not open. */
  signinUrl: null as string | null,
  /** The account being moved to, while no backup there is open yet. */
  switching: null as string | null,
  /** Bumped after each backup, restore or check, for screens to reload. */
  generation: 0,
  /** The result of the last check, also shown next to the Check buttons. */
  /** A newer version to offer (docs/UPDATES.md 4.3). */
  update: null as Available | null,
  /** An update being installed: download progress, then ready to restart. */
  updating: null as { done: number; total: number; ready: boolean } | null,
  /** Turn the computer off when this backup ends well. */
  shutdownAfter: false,
  /** Seconds left before the computer turns off; null when none is coming. */
  poweringOff: null as number | null,
})

export const settings = (): Settings | undefined => app.status?.settings

/** The Google account with this computer's backup, also when signed out. */
export const backupAccount = (): string | undefined => settings()?.account ?? settings()?.signed_out

function isUiError(err: unknown): err is UiError {
  return typeof err === 'object' && err !== null && 'kind' in err
}

export const errorKind = (err: unknown): string => (isUiError(err) ? err.kind : 'other')

/** An actionable sentence for an error. The raw text is in the log. */
export function explain(err: unknown): string {
  switch (errorKind(err)) {
    case 'wrong-key':
      return t('That is not the right password or recovery key.')
    case 'session':
      return t('Your Google session expired. Sign in again to continue: nothing already sent is lost.')
    case 'other-account':
      return t('Your backup is in the Google account {account}, and you signed in with another one. Sign in with that account, or choose “Change account…” at the top.', { account: backupAccount() ?? '' })
    case 'corrupt':
    case 'missing-blob':
      return t('Part of this backup is damaged or missing. Run “Check backup” in Settings.')
    case 'read':
      return t('A folder could not be read. Check that it still exists.')
    case 'no-chosen':
      return t('None of the folders you chose can be saved, so no backup was made: they are gone, or another choice leaves them out. In Settings, choose again what to save.')
    case 'settings':
      return t('The settings file of XkyHold-lx is damaged: ~/.config/xkyhold-lx/config.toml. Move it to another folder, open XkyHold-lx again and connect to your backup with its password. Your backup is not affected.')
    case 'refused':
      return t('Google Drive refused the request. Your Drive may be full.')
    case 'network':
      return t('Could not reach Google Drive. Check your connection and try again.')
    case 'aborted':
      return t('Stopped.')
    case 'format':
      return t('This is not an XkyHold backup, or it was made by a newer version.')
    case 'exists':
      return t('There is already a backup there. Choose it to connect, or use another name or folder.')
    case 'not-empty':
      return t('This folder has other files in it. Choose an empty folder or a new one.')
    case 'busy':
      return t('Another computer is using this backup, or one was cut off less than half an hour ago. Try again in a while.')
    case 'read-only':
      return t('This backup was made by XkyHold in a browser. You can restore from it, but new backups need a backup made by XkyHold-lx.')
    case 'disk-full':
      return t('The disk is full. Free some space on it, or use another one, and try again.')
    case 'no-permission':
      return t('XkyHold-lx may not write there. Choose another folder, or check its permissions and that the disk is not read-only.')
    case 'io':
    case 'not-found':
      return t('The backup could not be reached. If it is on a disk, check that the disk is connected. If it is in Google Drive, check that its folder is not in the trash.')
    case 'outside-home':
      return t('XkyHold-lx only works with what is inside your home folder.')
    case 'root':
      return t('XkyHold-lx does not run as administrator (root). Open it as yourself.')
    case 'update-download':
      return t('The new version could not be downloaded. Check your internet connection and try again.')
    case 'update-signature':
      return t('The download did not pass the signature check, so nothing was changed. Try again later.')
    case 'update-install':
      return t('The new version could not be put in place. Your version is unchanged.')
    case 'update-none':
      return t('There is no newer version.')
    case 'power-off':
      return t('The computer could not be turned off. Your backup is complete; turn the computer off yourself.')
    case 'update-check':
      return t('Could not look for a new version. Check your internet connection and try again.')
    case 'keyring':
      return t('The keyring is not available. Unlock it, or install GNOME Keyring or KWallet, and try again.')
    case 'no-client':
      return t('This copy of XkyHold-lx was built without Google Drive. Use a folder on this computer or a disk.')
    case 'locked':
      return t('Open your backup first.')
    case 'running-here':
      return t('A backup is already running on this computer. Wait for it to finish.')
    case 'needs-key':
      return t('Automatic backups need this computer to keep the key of your backup. Tick “Open this backup on this computer without the password” first.')
    case 'systemd':
      return t('This system does not let XkyHold-lx run on a schedule (systemd user timers are missing).')
    default:
      return t('Something went wrong. Please try again.')
  }
}

/** Shows an error in the banner and remembers whether signing in again helps. */
export function fail(err: unknown): void {
  app.error = explain(err)
  app.expired = errorKind(err) === 'session'
}

function applyTheme(theme: string): void {
  if (theme === 'light' || theme === 'dark') document.documentElement.dataset.theme = theme
  else delete document.documentElement.dataset.theme
}

/** Settings saved here, and still being saved: see `refresh`. */
let saves = 0
let saving = 0

export async function refresh(): Promise<Status> {
  const before = saves
  const status = await api.status()
  // It takes a while: a choice made meanwhile is newer than this answer.
  if ((saving > 0 || saves !== before) && app.status) status.settings = app.status.settings
  app.status = status
  applyLanguage(status.settings.language)
  applyTheme(status.settings.theme)
  if (status.job && !app.job) {
    app.job = { kind: status.job as Job['kind'], files: 0, bytes: 0, current: '', phase: null }
  }
  return status
}

/** Opens the configured backup with the keyring, or asks for the password. */
export async function openBackup(): Promise<void> {
  if (!app.status?.configured || app.status.open) return
  app.opening = true
  try {
    app.needsPassword = !(await api.openSaved())
    await refresh()
  } catch (err) {
    fail(err)
  } finally {
    app.opening = false
  }
}

export async function unlock(secret: Secret, remember: boolean): Promise<void> {
  await api.unlock(secret, remember)
  app.needsPassword = false
  app.error = null
  await refresh()
}

export async function signIn(): Promise<boolean> {
  app.signinUrl = null
  try {
    await api.signIn()
    app.error = null
    app.expired = false
    await refresh()
    if (app.status?.configured && !app.status.open) await openBackup()
    return true
  } catch (err) {
    // Cancelled by the user: nothing to explain.
    if (errorKind(err) !== 'aborted') fail(err)
    return false
  } finally {
    app.signinUrl = null
  }
}

export async function signOut(): Promise<void> {
  try {
    await api.signOut()
    app.error = null
    app.expired = false
  } catch (err) {
    fail(err)
  }
  await refresh()
}

/** Signs in to the account to move to. This computer stays with the one it has. */
export async function switchSignIn(): Promise<boolean> {
  app.signinUrl = null
  try {
    app.switching = await api.switchSignIn()
    app.error = null
    return true
  } catch (err) {
    if (errorKind(err) !== 'aborted') fail(err)
    return false
  } finally {
    app.signinUrl = null
  }
}

/** Stays with the account and the backup in use. */
export async function cancelSwitch(): Promise<void> {
  app.switching = null
  await api.switchCancel().catch(fail)
}

/** A backup in the other account is open: this computer moved there. */
export async function switched(automaticBefore: string): Promise<void> {
  app.switching = null
  app.needsPassword = false
  app.error = null
  app.expired = false
  app.notice = null
  const { settings } = await refresh()
  if (automaticBefore !== 'off' && settings.automatic === 'off') {
    app.notice = t('Automatic backups are now off: with this backup they cannot run by themselves.')
  }
}

/** Stops waiting for the browser to come back from Google. */
export const cancelSignIn = (): Promise<void> => api.cancelSignIn()

export async function saveSettings(patch: Parameters<typeof api.saveSettings>[0]): Promise<void> {
  saving++
  try {
    const saved = await api.saveSettings(patch)
    saves++
    if (app.status) app.status.settings = saved
    applyLanguage(saved.language)
    applyTheme(saved.theme)
  } catch (err) {
    fail(err)
  } finally {
    saving--
  }
}

function startJob(kind: Job['kind']): void {
  app.job = { kind, files: 0, bytes: 0, current: '', phase: null }
  app.error = null
  app.notice = null
  app.noticeFolder = null
}

/** "Turn off the computer when the backup finishes": for this backup only. */
export async function setShutdownAfter(on: boolean): Promise<void> {
  app.shutdownAfter = on
  await api.setShutdownAfter(on).catch(fail)
}

const POWER_OFF_SECONDS = 60
let countdown: ReturnType<typeof setInterval> | null = null

/** After a backup that went well: a minute to cancel, then off. */
function startPowerOff(): void {
  app.poweringOff = POWER_OFF_SECONDS
  countdown = setInterval(() => {
    if (app.poweringOff === null) return
    app.poweringOff -= 1
    if (app.poweringOff <= 0) void powerOffNow()
  }, 1000)
}

export function cancelPowerOff(): void {
  if (countdown) clearInterval(countdown)
  countdown = null
  app.poweringOff = null
}

export async function powerOffNow(): Promise<void> {
  cancelPowerOff()
  try {
    await api.powerOff()
  } catch (err) {
    fail(err)
  }
}

export async function backupNow(): Promise<void> {
  if (app.shutdownAfter) await api.setShutdownAfter(true).catch(fail)
  startJob('backup')
  try {
    await api.backupNow()
  } catch (err) {
    app.job = null
    fail(err)
  }
}

export async function restoreItems(
  snapshot: string,
  path: string[],
  ids: string[],
  original: boolean,
  folder: string,
  to: string | null,
  conflict: string,
): Promise<void> {
  startJob('restore')
  try {
    await api.restoreStart(snapshot, path, ids, original, folder, to, conflict)
  } catch (err) {
    app.job = null
    fail(err)
  }
}

export async function checkBackup(full: boolean): Promise<void> {
  startJob('check')
  try {
    await api.checkStart(full)
  } catch (err) {
    app.job = null
    fail(err)
  }
}

export const stopJob = (): Promise<void> => api.stopJob()

const num = (v: unknown): number => (typeof v === 'number' ? v : 0)

function finished(done: JobDone): void {
  app.job = null
  app.generation++
  // The choice was for this backup only.
  const shutdown = app.shutdownAfter && done.ok && !!done.shutdown
  if (done.kind === 'backup') app.shutdownAfter = false
  if (shutdown) startPowerOff()
  if (app.closing) void api.closeNow()
  if (!done.ok) {
    fail(done.error)
    void refresh()
    return
  }
  const s = done.summary ?? {}
  if (done.kind === 'backup') {
    const parts = [
      t('Backup complete: {files}, {size}; {sent} sent.', {
        files: fileCount(num(s.files)),
        size: formatBytes(num(s.bytes)),
        sent: formatBytes(num(s.uploaded)),
      }),
    ]
    if (num(s.missing) === 1) parts.push(t('1 folder you chose is missing.'))
    else if (num(s.missing) > 1) parts.push(t('{n} folders you chose are missing.', { n: num(s.missing) }))
    if (num(s.left_out) === 1) parts.push(t('1 folder you chose is left out by another choice.'))
    else if (num(s.left_out) > 1) parts.push(t('{n} folders you chose are left out by other choices.', { n: num(s.left_out) }))
    if (num(s.skipped) > 0) parts.push(t('{n} could not be read.', { n: fileCount(num(s.skipped)) }))
    if (num(s.forgotten) === 1) parts.push(t('1 old backup removed.'))
    else if (num(s.forgotten) > 1) parts.push(t('{n} old backups removed.', { n: num(s.forgotten) }))
    if (s.cleanup_failed) parts.push(t('Old backups could not be removed this time; they will be next time.'))
    if (s.check === true) parts.push(t('Checked: everything is there.'))
    app.notice = parts.join(' ')
    app.reminderDismissed = false
  } else if (done.kind === 'restore') {
    const parts = [t('Restored {files} ({size}).', { files: fileCount(num(s.files)), size: formatBytes(num(s.bytes)) })]
    if (num(s.existing) > 0) parts.push(t('{n} already there were left as they were.', { n: num(s.existing) }))
    if (num(s.bad_names) + num(s.unknown) > 0)
      parts.push(t('{n} could not be restored here.', { n: num(s.bad_names) + num(s.unknown) }))
    if (num(s.failed) > 0) {
      const names = Array.isArray(s.failed_names) ? s.failed_names.join(', ') : ''
      app.error = t('{n} could not be restored: {names}. Their data is damaged or missing in this backup, or the folder does not take them. Everything else was restored. An earlier backup may still have them.', {
        n: num(s.failed),
        names: num(s.failed) > 5 ? `${names}…` : names,
      })
    }
    app.notice = parts.join(' ')
    app.noticeFolder = typeof s.folder === 'string' ? s.folder : null
  } else if (s.ok) {
    app.notice = t('Your backup is complete and intact: {n} pieces of data checked.', { n: num(s.blobs).toLocaleString() })
  } else {
    app.error = t('Part of this backup is damaged or missing. Make a new backup now: it sends again everything this computer still has.')
  }
  void refresh()
}

/**
 * Looks for a newer version: at most once a day when the window opens, or
 * `now` from Settings (which reports a failure). Never during a job.
 */
export async function lookForUpdate(now: boolean): Promise<void> {
  try {
    app.update = await api.updateCheck(now)
    if (now) await refresh()
  } catch (err) {
    if (now) throw err
  }
}

/** "Not now": this version is not offered again; the next one is. */
export async function skipUpdate(): Promise<void> {
  if (!app.update) return
  const version = app.update.version
  app.update = null
  await api.updateSkip(version).catch(fail)
}

/** Can "Update" install here, or does it open the release page? */
export const updatesInPlace = (): boolean => ['appimage', 'appman'].includes(app.status?.install ?? '')

/**
 * "Update": an AppImage is replaced in place after its signature checks
 * out; elsewhere the release page opens (docs/UPDATES.md 4.4).
 */
export async function startUpdate(): Promise<void> {
  if (!app.update || app.job || app.updating) return
  if (!updatesInPlace()) {
    await api.openRelease(app.update.page).catch(fail)
    return
  }
  app.updating = { done: 0, total: 0, ready: false }
  const stop = await on.updateProgress((p) => {
    if (app.updating) Object.assign(app.updating, p)
  })
  try {
    const installed = await api.updateInstall()
    app.updating = installed ? { done: 0, total: 0, ready: true } : null
  } catch (err) {
    app.updating = null
    fail(err)
  } finally {
    stop()
  }
}

export async function restartAfterUpdate(): Promise<void> {
  await api.updateRestart().catch(fail)
}

/** The links of About: in the browser, and the address in the mail program. */
export async function openPage(page: 'privacy' | 'terms' | 'source' | 'mail' | 'apps'): Promise<void> {
  await api.openPage(page, i18n.lang === 'pt-PT').catch(fail)
}

export async function start(): Promise<void> {
  await on.progress((p) => {
    if (!app.job) return
    if (app.job.kind === 'backup' && p.kind !== 'backup') app.job.phase = p.kind as Job['phase']
    else Object.assign(app.job, { files: p.files, bytes: p.bytes, current: p.current })
  })
  await on.jobDone(finished)
  await on.signinUrl((url) => (app.signinUrl = url))
  await on.closeRequested(() => (app.closing = true))
  try {
    await refresh()
  } catch (err) {
    fail(err)
  }
  app.ready = true
  await openBackup()
  void lookForUpdate(false)
  // Automatic backups run in another process: notice them and their end.
  setInterval(() => {
    if (!app.job) void refresh().catch(() => {})
  }, 20_000)
}

/** What the last check found, in words. */
export function checkText(check: LastCheck): string {
  if (check.ok) return check.full ? t('Full check: your backup is complete and intact.') : t('Your backup is complete.')
  if (check.newest_ok)
    return t('Your latest backup is complete, but an older one lost data that this computer no longer has.')
  return t('Part of this backup is damaged or missing. Make a new backup now: it sends again everything this computer still has.')
}

/** The last check in one line, for lists. */
export function checkSummary(): string {
  const last = app.status?.settings.last_check
  if (app.job?.kind === 'check') return t('Checking…')
  if (!last) return t('Not checked yet')
  const when = formatWhen(last.time)
  if (last.ok) return t('{when}, no problems', { when })
  return last.newest_ok ? t('{when}, an older backup lost data', { when }) : t('{when}, problems found', { when })
}

/** The person knows why those files are gone. */
export async function lossesSeen(): Promise<void> {
  try {
    const saved = await api.lossesSeen()
    if (app.status) app.status.settings = saved
  } catch (err) {
    fail(err)
  }
}
