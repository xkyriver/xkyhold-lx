<script lang="ts">
  import { formatBytes } from './lib/format'
  import { t } from './lib/i18n.svelte'
  import { markNewsSeen, unseenNews } from './lib/news'
  import type { News } from './lib/news'
  import { reminder } from './lib/reminder'
  import { api } from './lib/api'
  import { app, backupNow, cancelPowerOff, powerOffNow, signIn, start, stopJob } from './state/app.svelte'
  import type { View } from './state/app.svelte'
  import AboutDialog from './ui/AboutDialog.svelte'
  import AccountMenu from './ui/AccountMenu.svelte'
  import Home from './ui/Home.svelte'
  import Report from './ui/Report.svelte'
  import Restore from './ui/Restore.svelte'
  import Settings from './ui/Settings.svelte'
  import Wizard from './ui/Wizard.svelte'
  import Loading from './ui/Loading.svelte'
  import UpdateNotice from './ui/UpdateNotice.svelte'
  import WhatsNew from './ui/WhatsNew.svelte'

  const tabs: { id: View; label: string }[] = [
    // i18n-keys
    { id: 'home', label: 'Home' },
    { id: 'restore', label: 'Restore' },
    { id: 'settings', label: 'Settings' },
  ]

  // The wizard stays up until it says it is done: the backup counts as set
  // up as soon as it is created, but the recovery key still has to be shown.
  let inWizard = $state(false)
  /** The wizard is up to move to another Google account. */
  let switching = $state(false)
  let aboutOpen = $state(false)
  void start()
  $effect(() => {
    if (app.ready && app.status && !app.status.configured) inWizard = true
  })

  // After an update, never to someone who is setting up. Opening or closing
  // the notice marks this version as seen.
  let unseen = $state.raw<News[] | null>(null)
  let newsNotice = $state(false)
  $effect(() => {
    if (unseen || !app.ready || !app.status) return
    unseen = unseenNews(app.status.version, app.status.configured)
    newsNotice = unseen.length > 0
  })

  function closeNotice() {
    newsNotice = false
    if (app.status) markNewsSeen(app.status.version)
  }

  function openNews() {
    closeNotice()
    app.newsOpen = 'unseen'
  }

  function finishWizard(view: View) {
    app.view = view
    inWizard = switching = false
  }

  // A backup is never started for the user: when one is due they are told,
  // on whichever screen they are, and choose.
  const due = $derived(reminder(app.status?.settings.last_backup?.time, app.status?.settings.remind_days ?? 1))
  const remind = $derived(
    !!app.status?.open && app.status.writable && !app.job && due.due && !app.reminderDismissed && app.view !== 'home',
  )

  function backUpFromReminder() {
    app.view = 'home'
    void backupNow()
  }

  async function stopAndClose() {
    await stopJob()
    // The window closes when the job reports that it stopped.
  }
</script>

<div class="shell">
  <header class="topbar">
    <span class="brand"><img src="/icon.svg" alt="" width="28" height="28" />XkyHold-lx</span>
    {#if app.ready && !inWizard}
      <nav class="tabs" aria-label={t('Sections')}>
        {#each tabs as tab (tab.id)}
          <button class="tab" aria-current={app.view === tab.id ? 'page' : undefined} onclick={() => ((app.view = tab.id), (app.page = null))}>
            {t(tab.label)}
          </button>
        {/each}
      </nav>
      <AccountMenu change={() => (inWizard = switching = true)} />
    {:else if app.switching}
      <span class="moving" title={app.switching}>{app.switching}</span>
    {/if}
  </header>

  <main class="page">
    {#if app.closing && app.job}
      <div class="banner warn" role="alert">
        <span>
          {app.job.kind === 'backup'
            ? t('A backup is running. If you close now it stops, and the next backup continues where it left off.')
            : t('XkyHold-lx is still working. Close anyway?')}
        </span>
        <button class="btn" onclick={() => (app.closing = false)}>{t('Keep working')}</button>
        <button class="btn danger" onclick={stopAndClose}>{t('Stop and close')}</button>
      </div>
    {/if}

    {#if !app.ready || !app.status}
      {#if app.error}
        <div class="banner warn" role="alert"><span>{app.error}</span></div>
      {:else}
        <Loading local />
      {/if}
    {:else if inWizard}
      <Wizard done={finishWizard} {switching} />
    {:else}
      {#if app.error}
        <div class="banner warn" role="alert">
          <span>{app.error}</span>
          {#if app.expired}
            <button class="btn" onclick={signIn}>{t('Sign in again')}</button>
          {:else}
            <button class="link" onclick={() => (app.reporting = true)}>{t('Report a problem')}</button>
          {/if}
          <button class="link" onclick={() => (app.error = null)}>{t('Dismiss')}</button>
        </div>
      {/if}
      {#if app.notice}
        <div class="banner ok" role="status">
          <span>{app.notice}</span>
          {#if app.noticeFolder}
            <button class="btn" onclick={() => api.openFolder(app.noticeFolder!)}>{t('Open folder')}</button>
          {/if}
          <button class="link" onclick={() => (app.notice = null)}>{t('Dismiss')}</button>
        </div>
      {/if}
      {#if app.poweringOff !== null}
        <div class="banner warn" role="alert">
          <span>{t('Backup complete. The computer turns off in {n} seconds.', { n: app.poweringOff })}</span>
          <button class="btn danger" onclick={powerOffNow}>{t('Turn off now')}</button>
          <button class="btn" onclick={cancelPowerOff}>{t('Cancel')}</button>
        </div>
      {/if}
      {#if app.update && app.view === 'home'}
        <UpdateNotice />
      {/if}
      {#if newsNotice}
        <div class="banner info" role="status">
          <span>{t('XkyHold-lx has something new.')}</span>
          <button class="btn" onclick={openNews}>{t('See what’s new')}</button>
          <button class="link" onclick={closeNotice}>{t('Dismiss')}</button>
        </div>
      {/if}
      {#if app.signinUrl}
        <div class="banner info" role="status">
          <span>{t('If your browser did not open, copy this address into it:')} <span class="url">{app.signinUrl}</span></span>
        </div>
      {/if}

      {#if remind}
        <div class="banner info" role="status">
          <span>
            {#if due.days === null}
              {t('You have not made a backup yet.')}
            {:else if due.days <= 1}
              {t('Your last backup was more than a day ago.')}
            {:else}
              {t('Your last backup was {n} days ago.', { n: due.days })}
            {/if}
          </span>
          <button class="btn primary" onclick={backUpFromReminder}>{t('Back up now')}</button>
          <button class="btn" onclick={() => (app.reminderDismissed = true)}>{t('Not now')}</button>
        </div>
      {/if}

      {#if app.view === 'home'}
        <Home />
      {:else if app.view === 'restore'}
        <Restore />
      {:else}
        <Settings />
      {/if}
    {/if}
  </main>

  {#snippet signature()}XkyHold-lx v{app.status?.version ?? ''} by <span class="credit">xkyriver</span> on xion{/snippet}
  <footer class="footer">
    {#if app.ready && app.status && !inWizard}
      <span>{@render signature()}</span>
    {:else}
      <!-- No Settings yet, so About opens from here. -->
      <button class="link" onclick={() => (aboutOpen = true)}>{@render signature()}</button>
    {/if}
    {#if app.job && app.view !== 'home' && app.job.kind === 'backup'}
      <span>{t('Backing up…')} {formatBytes(app.job.bytes)}</span>
    {/if}
  </footer>
</div>

{#if aboutOpen}
  <AboutDialog close={() => (aboutOpen = false)} />
{/if}
{#if app.reporting}
  <Report close={() => (app.reporting = false)} />
{/if}
{#if app.newsOpen}
  <WhatsNew unseen={unseen ?? []} onlyUnseen={app.newsOpen === 'unseen'} close={() => (app.newsOpen = null)} />
{/if}

<style>
  .url {
    font-family: ui-monospace, monospace;
    word-break: break-all;
    user-select: all;
  }
</style>
