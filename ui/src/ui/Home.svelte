<script lang="ts">
  import { formatBytes } from '../lib/format'
  import { fileCount, formatWhen, t } from '../lib/i18n.svelte'
  import { reminder } from '../lib/reminder'
  import { app, backupNow, openBackup, stopJob } from '../state/app.svelte'
  import ShutdownOption from './ShutdownOption.svelte'
  import Unlock from './Unlock.svelte'

  const status = $derived(app.status!)
  const EVERY: Record<string, string> = {
    // i18n-keys
    hourly: 'every hour',
    daily: 'every day',
    weekly: 'every week',
  }
  const last = $derived(status.settings.last_backup)
  const working = $derived(app.job?.kind === 'backup')
  const skipped = $derived(last?.skipped_paths ?? [])
  let showSkipped = $state(false)
  const overdue = $derived(!!last && reminder(last.time, status.settings.remind_days).due)
  const where = $derived(
    status.settings.backup?.kind === 'drive'
      ? t('Google Drive · {name}', { name: status.settings.backup.name })
      : status.settings.backup?.path ?? '',
  )
</script>

{#if app.needsPassword && !status.open}
  <Unlock />
{:else}
  <section class="card center stack">
    <div class="mark" class:ok={!!last && !working && !overdue} class:due={overdue && !working} class:busy={working} aria-hidden="true">
      {#if working}
        <span class="spinner"></span>
      {:else if overdue}
        !
      {:else if last}
        ✓
      {:else}
        ↑
      {/if}
    </div>

    {#if working && app.job?.cleaning}
      <h1>{t('Removing old backups…')}</h1>
      <p class="small muted">{t('Your new backup is already safe.')}</p>
    {:else if working && app.job}
      <h1>{t('Backing up…')}</h1>
      {#if app.job.files === 0 && !app.job.current}
        <p class="muted">{t('Getting ready…')}</p>
      {:else}
        <p class="muted">{fileCount(app.job.files)} · {formatBytes(app.job.bytes)}</p>
      {/if}
      <p class="small muted current">{app.job.current || ' '}</p>
      <div><button class="btn" onclick={stopJob}>{t('Stop')}</button></div>
      {#if app.job.kind === 'backup'}<ShutdownOption />{/if}
      <p class="small muted">{t('Keep this window open until the backup finishes. If it stops, the next backup continues where it left off.')}</p>
    {:else}
      {#if app.opening}
        <h1>{t('Opening your backup…')}</h1>
      {:else if last && overdue}
        <h1>{t('Time for a backup')}</h1>
      {:else if last}
        <h1>{t('Your files are safe')}</h1>
      {:else}
        <h1>{t('No backup yet')}</h1>
        <p class="muted">{t('Make your first backup now.')}</p>
      {/if}
      {#if last}
        <p class="muted">
          {t('Last backup: {when}', { when: formatWhen(last.time) })}<br />
          {fileCount(last.files)} · {formatBytes(last.bytes)}
        </p>
      {/if}
      {#if status.open && !status.writable}
        <p class="small muted">
          {t('This backup was made by XkyHold in a browser. You can restore from it, but new backups need a backup made by XkyHold-lx.')}
        </p>
      {:else if status.open}
        {#if status.running_here}
          <p class="small muted">{t('An automatic backup is running right now. It finishes by itself, even with this window closed.')}</p>
        {/if}
        <div>
          <button class="btn primary big" onclick={backupNow} disabled={!!app.job || app.opening || status.running_here}>
            {t('Back up now')}
          </button>
        </div>
        <ShutdownOption />
        {#if status.settings.automatic !== 'off'}
          <p class="small muted">{t('Automatic backups are on: {when}.', { when: t(EVERY[status.settings.automatic]) })}</p>
        {/if}
      {:else if !app.opening}
        <div><button class="btn primary" onclick={openBackup}>{t('Try again')}</button></div>
      {/if}
      <p class="small muted">{where}</p>
    {/if}
  </section>

  {#if last?.skipped && !working}
    <p class="small muted">
      {last.skipped === 1
        ? t('1 file could not be read in the last backup.')
        : t('{n} files could not be read in the last backup.', { n: last.skipped })}
      {#if skipped.length}
        <button class="link" aria-expanded={showSkipped} onclick={() => (showSkipped = !showSkipped)}>
          {showSkipped ? t('Hide list') : t('Show which')}
        </button>
      {/if}
    </p>
    {#if showSkipped && skipped.length}
      <ul class="skipped small muted">
        {#each skipped as path (path)}<li>~/{path}</li>{/each}
      </ul>
      {#if last.skipped > skipped.length}
        <p class="small muted">{t('And {n} more.', { n: last.skipped - skipped.length })}</p>
      {/if}
      <p class="small muted">
        {t('Your user has no permission to open them, or they changed at that moment. The rest of the backup is complete. If you do not need them, leave their folder out in Settings.')}
      </p>
    {/if}
  {/if}
{/if}

<style>
  .skipped {
    max-height: 220px;
    margin: 0;
    padding-left: 18px;
    overflow: auto;
    overflow-wrap: anywhere;
  }

  .mark {
    width: 64px;
    height: 64px;
    margin: 4px auto 0;
    display: grid;
    place-items: center;
    font-size: 1.75rem;
    font-weight: 700;
    color: var(--muted);
    background: var(--surface-2);
    border-radius: 50%;
  }

  .mark.ok {
    color: var(--ok);
    background: var(--ok-soft);
  }

  .mark.due {
    color: var(--warn);
    background: var(--warn-soft);
  }

  .mark.busy {
    background: var(--accent-soft);
  }

  .spinner {
    width: 28px;
    height: 28px;
    border: 3px solid var(--accent);
    border-right-color: transparent;
    border-radius: 50%;
    animation: spin 0.9s linear infinite;
  }

  @keyframes spin {
    to {
      transform: rotate(360deg);
    }
  }

  @media (prefers-reduced-motion: reduce) {
    .spinner {
      animation-duration: 4s;
    }
  }

  .current {
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }
</style>
