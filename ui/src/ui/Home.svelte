<script lang="ts">
  import { formatBytes } from '../lib/format'
  import { fileCount, formatWhen, t } from '../lib/i18n.svelte'
  import { reminder } from '../lib/reminder'
  import { app, backupAccount, backupNow, checkSummary, checkText, lossesSeen, openBackup, stopJob } from '../state/app.svelte'
  import type { Page } from '../state/app.svelte'
  import Fold from './Fold.svelte'
  import Loading from './Loading.svelte'
  import PasswordCheck from './PasswordCheck.svelte'
  import Row from './Row.svelte'
  import ShutdownOption from './ShutdownOption.svelte'
  import StatusCard from './StatusCard.svelte'
  import Unlock from './Unlock.svelte'

  const status = $derived(app.status!)
  const EVERY: Record<string, string> = {
    // i18n-keys
    off: 'Off',
    hourly: 'Every hour',
    daily: 'Every day',
    weekly: 'Every week',
  }
  const last = $derived(status.settings.last_backup)
  const working = $derived(app.job?.kind === 'backup')
  const skipped = $derived(last?.skipped_paths ?? [])
  const losses = $derived(last?.losses)
  // Answered by choosing again: what is no longer chosen is not missing.
  const missing = $derived((last?.missing ?? []).filter((p) => status.settings.what.only.includes(p)))
  const check = $derived(status.settings.last_check)
  const damaged = $derived(!!check && !check.ok && !check.newest_ok)
  // A new backup is there, but something about it needs the person.
  const problems = $derived((damaged ? 1 : 0) + (missing.length > 0 ? 1 : 0) + (losses ? 1 : 0))
  const overdue = $derived(!!last && reminder(last.time, status.settings.remind_days).due)
  const target = $derived(status.settings.backup)

  const title = $derived.by(() => {
    if (!last && app.opening) return t('Opening your backup…')
    if (!last) return t('No backup yet')
    if (overdue) return t('Time for a backup')
    if (problems === 1) return t('Your backup needs your attention')
    if (problems > 1) return t('{n} things need your attention', { n: problems })
    return t('Your files are safe')
  })

  const paths = (list: string[]) => list.map((p) => `~/${p}`).join(', ')

  function settings(page: Page | null) {
    app.view = 'settings'
    app.page = page
  }

  /** The backup that still has the missing files. */
  function openBefore() {
    app.restoreFrom = losses?.before ?? null
    app.view = 'restore'
  }
</script>

{#if app.needsPassword && !status.open}
  <Unlock />
{:else if working && app.job}
  {#if app.job.phase === 'repair'}
    <StatusCard mark="busy" title={t('Repairing your backup…')}>
      <p class="small muted">{t('The last check found missing data. What this computer still has is sent again.')}</p>
      <div><button class="btn" onclick={stopJob}>{t('Stop')}</button></div>
    </StatusCard>
  {:else if app.job.phase === 'check'}
    <StatusCard mark="busy" title={t('Checking your backup…')}>
      <p class="small muted">{t('Your new backup is made. Once a month, XkyHold-lx makes sure that every part of it is there.')}</p>
      <div><button class="btn" onclick={stopJob}>{t('Skip the check')}</button></div>
      <ShutdownOption />
    </StatusCard>
  {:else if app.job.phase === 'cleanup'}
    <StatusCard mark="busy" title={t('Removing old backups…')} line={t('Your new backup is already safe.')} />
  {:else}
    <StatusCard
      mark="busy"
      title={t('Backing up…')}
      line={app.job.files === 0 && !app.job.current ? t('Getting ready…') : `${fileCount(app.job.files)} · ${formatBytes(app.job.bytes)}`}
    >
      <p class="small muted current">{app.job.current || ' '}</p>
      <div><button class="btn" onclick={stopJob}>{t('Stop')}</button></div>
      <ShutdownOption />
      <p class="small muted">{t('Keep this window open until the backup finishes. If it stops, the next backup continues where it left off.')}</p>
    </StatusCard>
  {/if}
{:else}
  <StatusCard
    mark={overdue || problems > 0 ? 'due' : last ? 'ok' : 'none'}
    {title}
    line={last ? t('Last backup: {when}', { when: formatWhen(last.time) }) : app.opening ? '' : t('Make your first backup now.')}
  >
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
    {:else if app.opening}
      <!-- What is known shows at once; only the button waits. -->
      <div class="row">
        <button class="btn primary big" disabled>{t('Back up now')}</button>
        <Loading label={t('Opening your backup…')} />
      </div>
    {:else}
      <div><button class="btn primary" onclick={openBackup}>{t('Try again')}</button></div>
    {/if}
  </StatusCard>

  {#if problems > 0}
    <div class="group">
      {#if damaged && check}
        <Fold icon="shield" warn label={t('Part of your backup is damaged')} value={formatWhen(check.time)}>
          <p class="small muted">{checkText(check)}</p>
        </Fold>
      {/if}
      {#if missing.length > 0}
        <Fold icon="folder" warn label={t('Folders you chose to save are missing')} value={paths(missing)}>
          <p class="small">{t('They were not there at the last backup, so they are not in it:')}</p>
          <ul class="paths small">
            {#each missing as path (path)}<li>~/{path}</li>{/each}
          </ul>
          <p class="small muted">
            {t('If you renamed or moved them, choose them again. If you deleted them, take them off the list. Earlier backups that have them are kept until then.')}
          </p>
          <div><button class="btn" onclick={() => settings('what')}>{t('Choose what to save')}</button></div>
        </Fold>
      {/if}
      {#if losses}
        <Fold icon="file" warn label={t('Files are missing from your home folder')} value={paths(losses.places.map((p) => p.path))}>
          <p class="small">
            {t('Compared with an earlier backup ({when}), these places have far fewer files:', { when: formatWhen(losses.before) })}
          </p>
          <ul class="paths small">
            {#each losses.places as place (place.path)}
              <li>~/{place.path} <span class="muted">· {t('{n} fewer', { n: fileCount(place.files) })}</span></li>
            {/each}
          </ul>
          <p class="small muted">
            {t('If you deleted or moved them, all is well. If not, that backup still has them. Old backups are kept until you answer.')}
          </p>
          <div class="row">
            <button class="btn" onclick={lossesSeen}>{t('It was me')}</button>
            <button class="btn" onclick={openBefore} disabled={!status.open || !!app.job}>{t('See that backup')}</button>
          </div>
        </Fold>
      {/if}
    </div>
  {/if}

  {#if status.password_due}
    <PasswordCheck />
  {/if}

  <div class="group">
    <Row
      icon={target?.kind === 'drive' ? 'cloud' : 'disk'}
      label={target?.kind === 'drive' ? t('Google Drive · {name}', { name: target.name }) : (target?.path ?? '')}
      value={[target?.kind === 'drive' && backupAccount(), last && `${fileCount(last.files)} · ${formatBytes(last.bytes)}`].filter(Boolean).join(' · ')}
      open={() => settings('place')}
    />
    <Row icon="clock" label={t('Automatic backup')} value={t(EVERY[status.settings.automatic])} open={() => settings(null)} />
    <Row icon="shield" label={t('Check backup')} value={checkSummary()} warn={!!check && !check.ok} open={() => settings('check')} />
    {#if last?.skipped}
      <Fold
        icon="file"
        label={last.skipped === 1
          ? t('1 file could not be read in the last backup.')
          : t('{n} files could not be read in the last backup.', { n: last.skipped })}
      >
        {#if skipped.length}
          <ul class="paths small muted">
            {#each skipped as path (path)}<li>~/{path}</li>{/each}
          </ul>
          {#if last.skipped > skipped.length}
            <p class="small muted">{t('And {n} more.', { n: last.skipped - skipped.length })}</p>
          {/if}
        {/if}
        <p class="small muted">
          {t('Your user has no permission to open them, or they changed at that moment. The rest of the backup is complete. If you do not need them, leave their folder out in Settings.')}
        </p>
      </Fold>
    {/if}
  </div>
{/if}

<style>
  .paths {
    max-height: 220px;
    margin: 0;
    padding-left: 18px;
    overflow: auto;
    overflow-wrap: anywhere;
  }

  .current {
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }
</style>
