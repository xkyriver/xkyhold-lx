<script lang="ts">
  import { formatWhen, t } from '../../lib/i18n.svelte'
  import { app, checkBackup, checkText, stopJob } from '../../state/app.svelte'

  const status = $derived(app.status!)
  const last = $derived(status.settings.last_check)
  const checking = $derived(app.job?.kind === 'check')
</script>

{#if checking}
  <div class="banner info" role="status">
    <span>
      {t('Checking…')}
      {#if app.job!.files > 0}{t('{n} pieces of data checked', { n: app.job!.files.toLocaleString() })}{/if}
    </span>
    <button class="btn" onclick={stopJob}>{t('Stop')}</button>
  </div>
{:else if last}
  <div class="banner {last.ok ? 'ok' : 'warn'}" role="status">
    <span>{formatWhen(last.time)}: {checkText(last)}</span>
  </div>
{/if}
<p class="small muted">{t('Runs by itself once a month, after a backup. The full check also reads all of the backup, which takes longer.')}</p>
<div class="row">
  <button class="btn" onclick={() => checkBackup(false)} disabled={!status.open || !!app.job}>{t('Check')}</button>
  <button class="btn" onclick={() => checkBackup(true)} disabled={!status.open || !!app.job}>{t('Full check')}</button>
</div>
