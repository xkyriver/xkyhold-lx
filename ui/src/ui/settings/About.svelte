<script lang="ts">
  import { formatWhen, t } from '../../lib/i18n.svelte'
  import { app, explain, lookForUpdate, saveSettings } from '../../state/app.svelte'
  import Row from '../Row.svelte'
  import UpdateNotice from '../UpdateNotice.svelte'

  const status = $derived(app.status!)
  const s = $derived(status.settings)
  let looking = $state(false)
  let result = $state<{ ok: boolean; text: string } | null>(null)

  async function lookNow() {
    looking = true
    result = null
    try {
      await lookForUpdate(true)
      if (!app.update) result = { ok: true, text: t('You have the latest version.') }
    } catch (err) {
      result = { ok: false, text: explain(err) }
    } finally {
      looking = false
    }
  }
</script>

{#if app.update}
  <UpdateNotice withNotNow={false} />
{/if}
{#if result && (!result.ok || !app.update)}
  <div class="banner {result.ok ? 'ok' : 'warn'}" role="status"><span>{result.text}</span></div>
{/if}

<div class="group">
  <Row label="XkyHold-lx {status.version}" value={s.update_checked ? t('Last looked: {when}', { when: formatWhen(s.update_checked) }) : ''}>
    <button class="btn" onclick={lookNow} disabled={looking}>{looking ? t('Looking…') : t('Check now')}</button>
  </Row>
  <Row label={t('Tell me when a new version is available')} control="updates">
    <input id="updates" type="checkbox" checked={s.check_updates} onchange={(e) => saveSettings({ check_updates: e.currentTarget.checked })} />
  </Row>
</div>
<p class="small muted">
  {t('Once a day, XkyHold-lx reads a public file on GitHub to see the latest version. Nothing about you or your backup is sent.')}
</p>
